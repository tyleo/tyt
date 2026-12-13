use crate::{
    DecodeBase64, VoxjFile,
    validation::{Error, Result, collect_voxj_failures},
};

/// Checks a [`VoxjFile`] against the format's document rules, returning the
/// first failure. This is the fail-fast counterpart of
/// [`check_voxj_file`](crate::validation::check_voxj_file()), which runs every check and
/// reports each result; both share one set of checks, listed there. The
/// geometry checks decode each object's blocks through `dependencies`.
pub fn validate_voxj_file<D: DecodeBase64>(dependencies: &D, file: &VoxjFile) -> Result<()> {
    match collect_voxj_failures(dependencies, file).into_iter().next() {
        Some((_, message)) => Err(Error::Invalid(message)),
        None => Ok(()),
    }
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        DependenciesImpl, VoxjPalette, VoxjPositionBlock, VoxjProperty, VoxjSampleBlock,
        VoxjValuePool,
        test::{flipbook, node, node_transform_mut, standard_base64, valid_file},
        validation::validate_voxj_file,
    };

    /// A property of `name` bound to value pool `value_pool`.
    fn property(name: &str, value_pool: usize) -> VoxjProperty {
        VoxjProperty {
            name: name.to_owned(),
            value_pool,
        }
    }

    #[test]
    fn accepts_a_valid_document() {
        assert!(validate_voxj_file(&DependenciesImpl, &valid_file()).is_ok());
    }

    #[test]
    fn rejects_unrecognized_version() {
        let mut file = valid_file();
        file.version = 2;
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_an_empty_value_pool() {
        let mut file = valid_file();
        // Nothing indexes into it, so the empty value pool is valid.
        file.main
            .runtime_state
            .value_pools
            .push(VoxjValuePool::Float(vec![]));
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_duplicate_property_name() {
        let mut file = valid_file();
        // Two properties of the same name; keep the row arity valid so the
        // duplicate is the only fault.
        file.main.runtime_state.palettes[0] = VoxjPalette {
            properties: vec![property("baseColor", 0), property("baseColor", 0)],
            materials: (0..4).map(|i| vec![i, i]).collect(),
        };
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_empty_property_name() {
        let mut file = valid_file();
        file.main.runtime_state.palettes[0].properties = vec![property("", 0)];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_material_row_arity_mismatch() {
        let mut file = valid_file();
        // One property but rows of two value-indices.
        file.main.runtime_state.palettes[0].materials = (0..4).map(|i| vec![i, i]).collect();
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_materials_value_index_out_of_range() {
        let mut file = valid_file();
        // Value pool 0 has four values, so value-index 9 is out of range.
        file.main.runtime_state.palettes[0].materials = vec![vec![0], vec![1], vec![2], vec![9]];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_property_value_pool_out_of_range() {
        let mut file = valid_file();
        // The document has two value pools; value pool 9 is out of range.
        file.main.runtime_state.palettes[0].properties = vec![property("baseColor", 9)];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_a_palette_without_materials() {
        let mut file = valid_file();
        // No layer references it, so the material-less palette is valid.
        file.main.runtime_state.palettes.push(VoxjPalette {
            properties: vec![property("baseColor", 0)],
            materials: vec![],
        });
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_ragged_material_rows() {
        let mut file = valid_file();
        // Two properties but a short second row; every row must hold
        // exactly one value-index per property.
        file.main.runtime_state.palettes[0] = VoxjPalette {
            properties: vec![property("baseColor", 0), property("metallic", 0)],
            materials: vec![vec![0, 1], vec![0]],
        };
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_a_property_less_palette_sampled_by_voxels() {
        let mut file = valid_file();
        // With no properties every row is empty, but each row is still
        // one material, so M stays 4 and the object's samples of materials 1
        // and 3 stay in range.
        file.main.runtime_state.palettes[0] = VoxjPalette {
            properties: vec![],
            materials: vec![vec![], vec![], vec![], vec![]],
        };
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_a_property_less_palette_with_value_indices() {
        let mut file = valid_file();
        // Without properties every row must be empty; a stray
        // value-index violates the row rule.
        file.main.runtime_state.palettes[0] = VoxjPalette {
            properties: vec![],
            materials: vec![vec![0]; 4],
        };
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_layer_out_of_range() {
        let mut file = valid_file();
        file.main.runtime_state.objects[0].layers = vec![5];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_two_layers_sharing_a_palette() {
        let mut file = valid_file();
        // Two layers may reference the same palette; each carries its own
        // material channel over the two voxels.
        file.main.runtime_state.objects[0].layers = vec![0, 0];
        file.main.runtime_state.objects[0].voxel_samples =
            VoxjSampleBlock::RawJson(vec![vec![1, 3], vec![0, 2]]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_sample_material_out_of_range() {
        let mut file = valid_file();
        // Palette 0 has four materials; material 9 is out of range. One channel,
        // two voxels: voxel 0 samples material 1, voxel 1 samples material 9.
        file.main.runtime_state.objects[0].voxel_samples =
            VoxjSampleBlock::RawJson(vec![vec![1, 9]]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_position_out_of_bounds() {
        let mut file = valid_file();
        file.main.runtime_state.objects[0].voxel_positions =
            VoxjPositionBlock::RawJson(vec![[0, 0, 0], [5, 0, 0]]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_duplicate_position() {
        let mut file = valid_file();
        file.main.runtime_state.objects[0].voxel_positions =
            VoxjPositionBlock::RawJson(vec![[0, 0, 0], [0, 0, 0]]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_child_node_out_of_range() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[0] = node(vec![9], vec![0]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_duplicate_child_node() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[0] = node(vec![1, 1], vec![0]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_child_object_out_of_range() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[0] = node(vec![1], vec![9]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_duplicate_child_object() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[0] = node(vec![1], vec![0, 0]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_a_flipbook() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[1] = flipbook(0, vec![0]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_flipbook_frame_out_of_range() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[1] = flipbook(0, vec![9]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_duplicate_flipbook_frame() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[1] = flipbook(0, vec![0, 0]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_flipbook_rest_frame_out_of_range() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[1] = flipbook(1, vec![0]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_flipbook_without_frames() {
        let mut file = valid_file();
        file.main.runtime_state.nodes[1] = flipbook(0, Vec::new());
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_root_out_of_range() {
        let mut file = valid_file();
        file.main.runtime_state.root_nodes = vec![9];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_duplicate_root() {
        let mut file = valid_file();
        file.main.runtime_state.root_nodes = vec![0, 0];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_a_cycle() {
        let mut file = valid_file();
        // node 0 -> node 1 -> node 0.
        file.main.runtime_state.nodes[0] = node(vec![1], vec![0]);
        file.main.runtime_state.nodes[1] = node(vec![0], vec![]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_a_shared_child_dag() {
        let mut file = valid_file();
        // Both nodes share a third leaf node; legal in a DAG.
        file.main.runtime_state.nodes = vec![
            node(vec![2], vec![]),
            node(vec![2], vec![]),
            node(vec![], vec![]),
        ];
        file.main.runtime_state.root_nodes = vec![0, 1];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_zero_scale() {
        let mut file = valid_file();
        node_transform_mut(&mut file.main.runtime_state.nodes[0]).scale = [1.0, 0.0, 1.0];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_non_unit_rotation() {
        let mut file = valid_file();
        // Length squared 4, well outside the unit tolerance.
        node_transform_mut(&mut file.main.runtime_state.nodes[0]).rotation = [0.0, 0.0, 0.0, 2.0];
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn accepts_bitmap_positions() {
        let mut file = valid_file();
        // Cells 0 and 1 of the [2, 1, 1] grid occupied: bits 11 then six zero
        // pad bits, byte 0xC0. Two voxels, so the raw samples still fit.
        file.main.runtime_state.objects[0].voxel_positions =
            VoxjPositionBlock::BitmapBase64(standard_base64(&[0xC0]));
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn accepts_hilbert_positions() {
        let mut file = valid_file();
        // The spec's 2 x 2 x 1 example: Hilbert indices [0, 3, 4, 7] decode to
        // (0,0,0), (0,1,0), (1,1,0), (1,0,0), so bounds are [2, 2, 1] and there
        // are four voxels.
        file.main.runtime_state.objects[0].bounds = [2, 2, 1];
        file.main.runtime_state.objects[0].voxel_positions =
            VoxjPositionBlock::HilbertDeltaVarintBase64("AAMBAw==".to_owned());
        file.main.runtime_state.objects[0].voxel_samples =
            VoxjSampleBlock::RawJson(vec![vec![0, 1, 2, 3]]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_ok());
    }

    #[test]
    fn rejects_bitmap_with_nonzero_pad_bits() {
        let mut file = valid_file();
        // Byte 0xC1 sets one of the six pad bits past the two occupied cells.
        file.main.runtime_state.objects[0].voxel_positions =
            VoxjPositionBlock::BitmapBase64(standard_base64(&[0xC1]));
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }

    #[test]
    fn rejects_zero_delta_hilbert() {
        let mut file = valid_file();
        // Deltas [0, 0] prefix-sum to indices [0, 0], so the second voxel
        // repeats the first's position; the unique-positions check catches it,
        // which is how the strictly-positive-delta rule is enforced.
        file.main.runtime_state.objects[0].bounds = [1, 1, 1];
        file.main.runtime_state.objects[0].voxel_positions =
            VoxjPositionBlock::HilbertDeltaVarintBase64(standard_base64(&[0x00, 0x00]));
        file.main.runtime_state.objects[0].voxel_samples =
            VoxjSampleBlock::RawJson(vec![vec![0, 0]]);
        assert!(validate_voxj_file(&DependenciesImpl, &file).is_err());
    }
}
