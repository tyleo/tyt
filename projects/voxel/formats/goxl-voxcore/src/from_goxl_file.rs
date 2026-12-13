use crate::{Error, GoxlVoxMain, Result, goxl_ext_from_file};
use branded_id::{IteratorExt, U32Id};
use goxl::{GoxlBlock, GoxlFile};
use std::collections::{HashMap, HashSet};
use ty_math::{TySrgbaU8, TyTransformF64, TyVector3U32};
use voxcore::{
    BVoxMaterial, BVoxObject, BVoxPalette, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain,
    VoxObject, VoxPalette, VoxValuePool, color::lin_srgba_f64_from_srgba_u8, material::BASE_COLOR,
};

/// Loads a Goxel [`GoxlFile`] into a [`GoxlVoxMain`], the inverse of
/// [`to_goxl_file`](crate::to_goxl_file()). The shared `BL16` voxel blocks
/// become objects sharing one `baseColor` palette, and the `LAYR` layers become
/// root hierarchy nodes with no transform, each placing the blocks it stamps.
/// Goxel is Z-up, so every block turns onto voxcore's Y-up axes. The rest of
/// the file, the placements included, goes to the ext.
///
/// Errors on a layer placement that references a block outside the block list,
/// or on a cross-reference the checked insertions reject.
pub fn from_goxl_file(file: &GoxlFile) -> Result<GoxlVoxMain> {
    let mut main = VoxMain::default();

    let (palette, material_ids) = build_palette(&mut main, file);
    let palette_id = main.retain_palette(palette)?;

    for block in &file.blocks {
        // A Goxel block is a fixed 16-cube; it becomes the object's build
        // volume, turned to Y-up, with its live voxels wherever they sit
        // inside it.
        main.retain_object(build_object(block, palette_id, &material_ids).zup_to_yup())?;
    }

    // Every layer node is a root, in stored order.
    let nodes = build_layer_nodes(file, main.object_count())?;
    let root_ids = main.retain_hierarchy_nodes(nodes)?;
    main.set_root_hierarchy_node_ids(root_ids)?;

    Ok(main.put_ext(goxl_ext_from_file(file)))
}

/// Builds the one shared palette: a color value pool of one entry per distinct
/// color across every block's solid voxels, bound to `baseColor`, with
/// one material per color and a map from a color to its material. The
/// value pool is added to `main`.
fn build_palette(
    main: &mut VoxMain<()>,
    file: &GoxlFile,
) -> (VoxPalette, HashMap<[u8; 4], U32Id<BVoxMaterial>>) {
    let mut order: Vec<[u8; 4]> = Vec::new();
    let mut seen: HashSet<[u8; 4]> = HashSet::new();
    for block in &file.blocks {
        for voxel in &block.voxels {
            if voxel.is_empty() {
                continue;
            }
            let color = [voxel.r, voxel.g, voxel.b, voxel.a];
            if seen.insert(color) {
                order.push(color);
            }
        }
    }
    // Colors decode to linear light and ride in a shared `vec-4-float` value
    // pool. Each material draws one value id into it.
    let value_pool_id = main.retain_value_pool(
        VoxValuePool::vec_4_float(
            order
                .iter()
                .map(|&color| <[f64; 4]>::from(lin_srgba_f64_from_srgba_u8(TySrgbaU8::from(color))))
                .collect(),
        )
        .expect("byte-derived components are finite"),
    );

    let mut palette = VoxPalette::default();
    palette
        .retain_property(BASE_COLOR.to_owned(), value_pool_id)
        .expect("the property names are distinct");
    let mut material_ids = HashMap::with_capacity(order.len());
    for (value_id, color) in order.iter().enumerate_ids() {
        let material_id = palette
            .retain_material(vec![value_id])
            .expect("one value id for the one property");
        material_ids.insert(*color, material_id);
    }

    (palette, material_ids)
}

/// Builds an object from a block: a dense `16 x 16 x 16` grid referencing the
/// shared palette on one layer, each solid voxel sampling its color material.
fn build_object(
    block: &GoxlBlock,
    palette_id: U32Id<BVoxPalette>,
    material_ids: &HashMap<[u8; 4], U32Id<BVoxMaterial>>,
) -> VoxObject {
    let size = GoxlBlock::SIZE;
    let mut object = VoxObject::new(String::new(), TyVector3U32::new(size, size, size))
        .expect("a 16-cubed block fits the dense grid");

    // The single layer is the color.
    object
        .retain_layer(palette_id)
        .expect("a new object has no live voxels");

    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let Some(voxel) = block.voxel(x, y, z) else {
                    continue;
                };
                if voxel.is_empty() {
                    continue;
                }
                let color = [voxel.r, voxel.g, voxel.b, voxel.a];
                let material_id = material_ids
                    .get(&color)
                    .copied()
                    .expect("every solid color is in the palette");
                let voxel_id = object
                    .voxel_id(TyVector3U32::new(x, y, z))
                    .expect("a coordinate inside the block is inside the grid");
                object
                    .retain_voxel(voxel_id, &[material_id])
                    .expect("one sample for the one layer");
            }
        }
    }

    object
}

/// Builds the hierarchy nodes, one per layer in stored order. A layer node
/// places the distinct blocks it stamps, deduplicated to satisfy voxcore's
/// per-node uniqueness rule; the exact placement list rides in the ext. Errors
/// on a placement that references a block outside the block list.
fn build_layer_nodes(file: &GoxlFile, object_count: usize) -> Result<Vec<VoxHierarchyNode>> {
    let mut nodes = Vec::with_capacity(file.layers.len());
    for layer in &file.layers {
        let mut child_object_ids = Vec::new();
        let mut seen = HashSet::new();
        for placement in &layer.blocks {
            let index = placement.block_index;
            if index < 0 || index as usize >= object_count {
                return Err(Error::invalid(format!(
                    "layer block placement references block {index}, which does not exist"
                )));
            }
            if seen.insert(index) {
                child_object_ids.push(U32Id::<BVoxObject>::from_u32(index as u32));
            }
        }
        nodes.push(VoxHierarchyNode {
            name: layer.name.clone(),
            transform: TyTransformF64::default(),
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: Vec::new(),
                child_object_ids,
            },
        });
    }
    Ok(nodes)
}

#[cfg(test)]
mod tests {
    use crate::{from_goxl_file, to_goxl_file};
    use goxl::{GoxlBlock, GoxlFile, GoxlLayer, GoxlLayerBlock, GoxlVoxel};
    use ty_math::{TyVector3I32, TyVector3U32};

    /// A block turns onto Y-up axes: Goxel's `+y` becomes `-z`, and the
    /// block's box re-seats below its node.
    #[test]
    fn turns_blocks_onto_y_up() {
        let size = GoxlBlock::SIZE as usize;
        let mut voxels = vec![GoxlVoxel::default(); size * size * size];
        // The cell at `(0, 1, 2)` in storage order.
        voxels[size + 2 * size * size] = GoxlVoxel {
            r: 1,
            g: 2,
            b: 3,
            a: 255,
        };
        let file = GoxlFile {
            blocks: vec![GoxlBlock { voxels }],
            ..Default::default()
        };

        let main = from_goxl_file(&file).unwrap();

        let (_, object) = main.iter_objects().next().unwrap();

        assert_eq!(object.bounds(), TyVector3U32::splat(GoxlBlock::SIZE));

        assert_eq!(object.origin(), TyVector3I32::new(0, 0, -16));

        let voxel_id = object.iter_live().next().unwrap();

        assert_eq!(
            object.voxel_position(voxel_id),
            Some(TyVector3U32::new(0, 2, 14))
        );
    }

    #[test]
    fn rejects_a_dangling_layer_block_placement() {
        let file = GoxlFile {
            layers: vec![GoxlLayer {
                blocks: vec![GoxlLayerBlock {
                    block_index: 5,
                    position: [0, 0, 0],
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(from_goxl_file(&file).is_err());
    }

    /// A file with no solid voxels reads an empty palette and writes back.
    #[test]
    fn a_file_with_no_solid_voxels_reads_an_empty_palette() {
        let main = from_goxl_file(&GoxlFile::default()).unwrap();

        let (_, palette) = main.iter_palettes().next().unwrap();
        assert_eq!(palette.iter_materials().count(), 0);

        to_goxl_file(&main).unwrap();
    }
}
