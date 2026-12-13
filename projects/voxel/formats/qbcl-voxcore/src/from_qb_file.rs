use crate::{QbVoxMain, Result, base_color_palette, grid_object, qb_ext_from_file, translation};
use qbcl::qb::QbFile;
use voxcore::{VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain};

/// Loads a decoded Qubicle Binary [`QbFile`] into a [`QbVoxMain`], the inverse
/// of [`to_qb_file`](crate::to_qb_file()). Each matrix becomes an object
/// sharing one `baseColor` palette, placed by a root hierarchy node named for
/// the matrix at the matrix's scene position. The header flags go to the ext.
/// The per-voxel visibility bytes are not kept: the writer derives them from
/// the grid.
///
/// Errors on a matrix grid that exceeds the dense limit or whose voxels do not
/// fill it, or on a cross-reference the checked insertions reject.
pub fn from_qb_file(file: &QbFile) -> Result<QbVoxMain> {
    let mut main = VoxMain::default();

    let solid_colors = file
        .matrices
        .iter()
        .flat_map(|matrix| &matrix.voxels)
        .filter(|voxel| !voxel.is_empty())
        .map(|voxel| [voxel.r, voxel.g, voxel.b]);
    let (palette_id, material_ids) = base_color_palette(&mut main, solid_colors);

    let mut root_ids = Vec::with_capacity(file.matrices.len());
    for matrix in &file.matrices {
        // The matrix grid becomes the object's build volume directly. It may
        // carry empty margin around the live voxels.
        let object = grid_object(
            matrix.size,
            matrix.voxels.len(),
            palette_id,
            &material_ids,
            |x, y, z| {
                let voxel = matrix.voxel(x, y, z).expect("a full grid has every cell");
                (!voxel.is_empty()).then_some([voxel.r, voxel.g, voxel.b])
            },
        )?;
        let object_id = main.retain_object(object)?;
        let node = VoxHierarchyNode {
            name: matrix.name.clone(),
            transform: translation(matrix.position),
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: Vec::new(),
                child_object_ids: vec![object_id],
            },
        };
        root_ids.push(main.retain_hierarchy_node(node)?);
    }
    main.set_root_hierarchy_node_ids(root_ids)?;

    Ok(main.put_ext(qb_ext_from_file(file)))
}

#[cfg(test)]
mod tests {
    use crate::{from_qb_file, to_qb_file};
    use qbcl::qb::{QbFile, QbMatrix, QbVoxel};

    #[test]
    fn rejects_an_oversized_matrix() {
        let file = QbFile {
            matrices: vec![QbMatrix {
                name: String::new(),
                size: [2048, 2048, 2048],
                position: [0, 0, 0],
                voxels: Vec::new(),
            }],
            ..Default::default()
        };
        assert!(from_qb_file(&file).is_err());
    }

    /// A grid holding fewer voxels than its cells errors rather than loading
    /// with the missing cells dropped.
    #[test]
    fn rejects_a_grid_that_does_not_fill_its_size() {
        let file = QbFile {
            matrices: vec![QbMatrix {
                name: String::new(),
                size: [2, 1, 1],
                position: [0, 0, 0],
                voxels: vec![QbVoxel::new(1, 2, 3)],
            }],
            ..Default::default()
        };
        assert!(from_qb_file(&file).is_err());
    }

    /// A file with no solid voxels reads an empty palette and writes back.
    #[test]
    fn a_file_with_no_solid_voxels_reads_an_empty_palette() {
        let main = from_qb_file(&QbFile::default()).unwrap();

        let (_, palette) = main.iter_palettes().next().unwrap();
        assert_eq!(palette.iter_materials().count(), 0);

        to_qb_file(&main).unwrap();
    }
}
