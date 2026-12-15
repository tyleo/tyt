use crate::{Error, GoxlExtLayer, GoxlVoxMain, Result};
use branded_id::{SliceExt, U32Id};
use goxl::{
    GoxlBlock, GoxlCamera, GoxlDict, GoxlFile, GoxlImage, GoxlLayer, GoxlLayerBlock, GoxlLight,
    GoxlMaterial, GoxlPreview, GoxlShape, GoxlUnknownChunk, GoxlVoxel,
};
use std::collections::{HashMap, HashSet};
use ty_math::TyVector3U32;
use voxcore::{
    BVoxObject, Error as VoxError, VoxHierarchyNode, VoxObject,
    color::resolve_cell_color_or_transparent,
};

/// Writes a [`GoxlVoxMain`] to a Goxel [`GoxlFile`], the inverse of
/// [`from_goxl_file`](crate::from_goxl_file()). A loaded file writes back
/// exactly through its ext. A state
/// [`to_goxl_vox_main`](crate::to_goxl_vox_main()) gave its ext writes as a
/// file synthesized from the scene. Each object emits one `16 x 16 x 16` block
/// and the rest comes from the ext. A layer takes its node's name and stamps
/// its entry's placements. A live voxel is written solid. Goxel reads alpha 0
/// as an empty cell, so a fully transparent color is forced opaque and any
/// other alpha is kept. An empty cell is the transparent zero voxel.
///
/// Errors if:
///
/// 1. an object is larger than a `16 x 16 x 16` block, which
///    `to_goxl_vox_main` retiles for a bare state
/// 2. an object's `baseColor` draws from a non-color value pool
/// 3. the ext's layers are out of step with the hierarchy: a node has no
///    entry, an entry stamps objects its node does not place, or an entry
///    clones a layer id no entry has
/// 4. a node is a flipbook
/// 5. the state holds a clip
/// 6. a layer entry holds a shape Goxel does not define
/// 7. the preview has a zero side or holds other than `width * height` pixels
pub fn to_goxl_file(main: &GoxlVoxMain) -> Result<GoxlFile> {
    if let Some((clip_id, _)) = main.iter_clips().next() {
        return Err(VoxError::Clip { clip_id }.into());
    }

    let ext = main.ext();

    if let Some(preview) = &ext.preview {
        // `u64` so the product cannot overflow.
        let count = u64::from(preview.width) * u64::from(preview.height);
        if count == 0 || preview.pixels.len() as u64 != count {
            return Err(Error::invalid(format!(
                "goxl ext preview is {} x {} but holds {} pixels",
                preview.width,
                preview.height,
                preview.pixels.len()
            )));
        }
    }

    let layers = build_layers(main)?;

    // Each object is the author's build volume, a fixed Goxel 16-cube, so a
    // block is written from it at the original positions once turned back
    // to Z-up, its voxel colors read through the object's `baseColor` layer.
    let blocks = main
        .iter_objects()
        .enumerate()
        .map(|(index, (_, object))| block_from_object(main, index, &object.yup_to_zup()))
        .collect::<Result<_>>()?;

    Ok(GoxlFile {
        version: ext.version,
        image: GoxlImage {
            bounding_box: ext.image.bounding_box,
            extra: GoxlDict(ext.image.extra.clone()),
        },
        preview: ext.preview.as_ref().map(|preview| GoxlPreview {
            width: preview.width,
            height: preview.height,
            pixels: preview.pixels.clone(),
        }),
        blocks,
        materials: ext
            .materials
            .iter()
            .map(|material| GoxlMaterial {
                name: material.name.clone(),
                base_color: material.base_color,
                metallic: material.metallic,
                roughness: material.roughness,
                emission: material.emission,
                extra: GoxlDict(material.extra.clone()),
            })
            .collect(),
        layers,
        cameras: ext
            .cameras
            .iter()
            .map(|camera| GoxlCamera {
                name: camera.name.clone(),
                distance: camera.distance,
                orthographic: camera.orthographic,
                transform: camera.transform,
                active: camera.active,
                extra: GoxlDict(camera.extra.clone()),
            })
            .collect(),
        light: ext.light.as_ref().map(|light| GoxlLight {
            pitch: light.pitch,
            yaw: light.yaw,
            intensity: light.intensity,
            fixed: light.fixed,
            ambient: light.ambient,
            shadow: light.shadow,
            extra: GoxlDict(light.extra.clone()),
        }),
        unknown_chunks: ext
            .unknown_chunks
            .iter()
            .map(|chunk| GoxlUnknownChunk {
                id: chunk.id,
                data: chunk.data.clone(),
            })
            .collect(),
    })
}

/// Rebuilds a `16 x 16 x 16` block from the object at listing `index`: each
/// grid cell takes its color from the voxel's sampled material through the
/// object's `baseColor` layer, or the transparent zero voxel when empty.
/// Errors when the object is larger than a block.
fn block_from_object(main: &GoxlVoxMain, index: usize, object: &VoxObject) -> Result<GoxlBlock> {
    let size = GoxlBlock::SIZE;
    let bounds = object.bounds();
    if bounds.x > size || bounds.y > size || bounds.z > size {
        return Err(Error::invalid(format!(
            "object {index} is {} x {} x {} but a Goxel block is {size} x {size} x {size}",
            bounds.x, bounds.y, bounds.z
        )));
    }

    let cell_color = resolve_cell_color_or_transparent(main, object)?;
    let mut voxels = Vec::with_capacity((size * size * size) as usize);

    // Storage order is x fastest, then y, then z, matching the loop nesting.
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let voxel = object
                    .voxel_id(TyVector3U32::new(x, y, z))
                    .filter(|&voxel_id| object.is_live(voxel_id))
                    .map(|voxel_id| solid_voxel(cell_color.color(voxel_id)))
                    .unwrap_or_default();
                voxels.push(voxel);
            }
        }
    }

    Ok(GoxlBlock { voxels })
}

/// One solid Goxel voxel for a sampled `[r, g, b, a]` color. A live voxel must
/// be present, but Goxel reads alpha 0 as an empty cell, so a fully transparent
/// color is forced opaque; any other alpha is kept.
fn solid_voxel(rgba: [u8; 4]) -> GoxlVoxel {
    let alpha = if rgba[3] == 0 { 255 } else { rgba[3] };
    GoxlVoxel {
        r: rgba[0],
        g: rgba[1],
        b: rgba[2],
        a: alpha,
    }
}

/// Rebuilds the layers from the ext, one per hierarchy node in listing order.
/// Errors when the ext is out of step with the hierarchy.
fn build_layers(main: &GoxlVoxMain) -> Result<Vec<GoxlLayer>> {
    let layers = &main.ext().layers;
    let node_count = main.hierarchy_node_count();
    if layers.len() != node_count {
        return Err(Error::invalid(format!(
            "goxl ext has {} layer entries but the state has {node_count} hierarchy nodes",
            layers.len()
        )));
    }

    let index_by_object: HashMap<U32Id<BVoxObject>, i32> = main
        .iter_objects()
        .enumerate()
        .map(|(index, (object_id, _))| (object_id, index as i32))
        .collect();
    let ids: HashSet<i32> = layers.values().map(|layer| layer.id).collect();

    let mut built = Vec::with_capacity(node_count);
    for (node_id, node) in main.iter_hierarchy_nodes() {
        let Some(layer) = layers.get(&node_id) else {
            return Err(Error::invalid(format!(
                "goxl ext has no layer entry for node {node_id}"
            )));
        };

        let Some(child_object_ids) = node.child_object_ids() else {
            return Err(VoxError::FlipbookNode { node_id }.into());
        };
        let stamped = distinct(layer.placements.iter().map(|placement| placement.object_id));
        if stamped != child_object_ids {
            return Err(Error::invalid(format!(
                "goxl ext layer for node {} stamps objects {} but the node places {}",
                node_id,
                stamped.display_ids(),
                child_object_ids.display_ids()
            )));
        }
        if layer.base_id != 0 && !ids.contains(&layer.base_id) {
            return Err(Error::invalid(format!(
                "goxl ext layer for node {} clones layer id {} but no entry has it",
                node_id, layer.base_id
            )));
        }
        let shape = (layer.shape.as_deref())
            .map(|name| {
                GoxlShape::from_name(name).ok_or_else(|| {
                    Error::invalid(format!(
                        "goxl ext layer for node {node_id} has the shape `{name}`, which Goxel \
                         does not define"
                    ))
                })
            })
            .transpose()?;
        built.push(layer_from_provenance(node, layer, shape, &index_by_object));
    }

    Ok(built)
}

/// `values` without repeats, in first-seen order.
fn distinct(values: impl Iterator<Item = U32Id<BVoxObject>>) -> Vec<U32Id<BVoxObject>> {
    let mut seen = HashSet::new();
    values.filter(|value| seen.insert(*value)).collect()
}

/// Rebuilds one layer from its node and ext provenance: the node's name, the
/// placements at their objects' listing indices, and the clone or shape
/// definition.
fn layer_from_provenance(
    node: &VoxHierarchyNode,
    layer: &GoxlExtLayer,
    shape: Option<GoxlShape>,
    index_by_object: &HashMap<U32Id<BVoxObject>, i32>,
) -> GoxlLayer {
    GoxlLayer {
        name: node.name.clone(),
        id: layer.id,
        base_id: layer.base_id,
        material: layer.material,
        mode: layer.mode,
        visible: layer.visible,
        transform: layer.transform,
        blocks: layer
            .placements
            .iter()
            .map(|placement| GoxlLayerBlock {
                block_index: *index_by_object
                    .get(&placement.object_id)
                    .expect("a stamped object is one the node places"),
                position: placement.position,
            })
            .collect(),
        bounding_box: layer.bounding_box,
        image_path: layer.image_path.clone(),
        shape,
        color: layer.color,
        extra: GoxlDict(layer.extra.clone()),
    }
}

#[cfg(test)]
mod tests {
    use crate::{GoxlVoxMain, from_goxl_file, placement, synthesized_layer, to_goxl_file};
    use branded_id::U32Id;
    use goxl::{GoxlBlock, GoxlFile, GoxlLayer, GoxlLayerBlock, GoxlVoxel, fixtures::sample_file};
    use ty_math::{TyTransformF64, TyVector3F64, TyVector3I32, TyVector3U32};
    use voxcore::{
        BVoxHierarchyNode, BVoxObject, Error as VoxError, VoxHierarchyNode, VoxHierarchyNodeKind,
        VoxObject,
    };

    fn node_id(index: u32) -> U32Id<BVoxHierarchyNode> {
        U32Id::from_u32(index)
    }

    fn object_id(index: u32) -> U32Id<BVoxObject> {
        U32Id::from_u32(index)
    }

    #[test]
    fn round_trips_through_vox_main() {
        let file = sample_file();

        let main = from_goxl_file(&file).unwrap();

        assert_eq!(to_goxl_file(&main).unwrap(), file);
    }

    #[test]
    fn round_trips_the_default_file() {
        let file = GoxlFile::default();

        let main = from_goxl_file(&file).unwrap();

        assert_eq!(to_goxl_file(&main).unwrap(), file);
    }

    /// A layer may stamp the same block at several positions. The voxcore node
    /// lists the placed object once, but the ext keeps the full placement list,
    /// so the layer round-trips.
    #[test]
    fn round_trips_a_layer_stamping_one_block_twice() {
        let file = GoxlFile {
            blocks: vec![solid_block(10, 20, 30)],
            layers: vec![GoxlLayer {
                name: "L".to_owned(),
                blocks: vec![
                    GoxlLayerBlock {
                        block_index: 0,
                        position: [0, 0, 0],
                    },
                    GoxlLayerBlock {
                        block_index: 0,
                        position: [16, 0, 0],
                    },
                ],
                ..Default::default()
            }],
            ..Default::default()
        };

        let main = from_goxl_file(&file).unwrap();

        assert_eq!(to_goxl_file(&main).unwrap(), file);
    }

    /// A block of one color.
    fn solid_block(r: u8, g: u8, b: u8) -> GoxlBlock {
        GoxlBlock {
            voxels: vec![GoxlVoxel::new(r, g, b); GoxlBlock::SIZE.pow(3) as usize],
        }
    }

    /// A layer stamping `blocks` at their positions.
    fn stamping_layer(name: &str, id: i32, blocks: &[(i32, [i32; 3])]) -> GoxlLayer {
        GoxlLayer {
            name: name.to_owned(),
            id,
            blocks: blocks
                .iter()
                .map(|&(block_index, position)| GoxlLayerBlock {
                    block_index,
                    position,
                })
                .collect(),
            ..Default::default()
        }
    }

    /// Three blocks under three layers. Blocks 0 and 2 are each stamped twice.
    /// A surviving layer then keeps a repeated stamp.
    fn placed_blocks_file() -> GoxlFile {
        GoxlFile {
            blocks: vec![
                solid_block(10, 0, 0),
                solid_block(0, 20, 0),
                solid_block(0, 0, 30),
            ],
            layers: vec![
                stamping_layer(
                    "keep",
                    1,
                    &[(0, [0, 0, 0]), (1, [16, 0, 0]), (0, [32, 0, 0])],
                ),
                stamping_layer("drop", 2, &[(1, [0, 16, 0])]),
                stamping_layer("tail", 3, &[(2, [0, 0, 16]), (2, [0, 0, 32])]),
            ],
            ..Default::default()
        }
    }

    fn set_child_objects(main: &mut GoxlVoxMain, index: u32, child_object_ids: Vec<u32>) {
        let parent_node_id = node_id(index);

        let child_node_ids = main
            .hierarchy_node(parent_node_id)
            .unwrap()
            .child_node_ids()
            .to_vec();

        main.set_hierarchy_node_children(
            parent_node_id,
            child_node_ids,
            child_object_ids.into_iter().map(object_id).collect(),
        )
        .unwrap();
    }

    /// Dropping the middle layer and its block, then compacting, leaves the
    /// survivors' provenance keyed by their new ids. The first layer keeps its
    /// two stamps of block 0. The last layer stamps its block by its new id.
    /// The rebuilt file reloads to the loaded ext minus the released entries.
    #[test]
    fn released_entities_leave_the_survivors_provenance_aligned() {
        let file = placed_blocks_file();

        let mut main = from_goxl_file(&file).unwrap();

        let original = main.ext().clone();

        main.set_root_hierarchy_node_ids(vec![node_id(0), node_id(2)])
            .unwrap();

        set_child_objects(&mut main, 0, vec![0]);

        set_child_objects(&mut main, 1, Vec::new());

        main.release_hierarchy_node(node_id(1)).unwrap();

        main.release_object(object_id(1)).unwrap();

        main.gc().unwrap();

        // After the gc, node 2 is node 1 and object 2 is object 1.
        let mut expected = original;

        expected.layers.remove(&node_id(1));

        let mut tail = expected.layers.remove(&node_id(2)).unwrap();

        tail.placements = vec![placement(1, [0, 0, 16]), placement(1, [0, 0, 32])];

        expected.layers.insert(node_id(1), tail);

        expected.layers.get_mut(&node_id(0)).unwrap().placements =
            vec![placement(0, [0, 0, 0]), placement(0, [32, 0, 0])];

        assert_eq!(main.ext(), &expected);

        let rebuilt = to_goxl_file(&main).unwrap();

        let mut want = file;

        want.blocks.remove(1);

        want.layers.remove(1);

        want.layers[0] = stamping_layer("keep", 1, &[(0, [0, 0, 0]), (0, [32, 0, 0])]);

        want.layers[1] = stamping_layer("tail", 3, &[(1, [0, 0, 16]), (1, [0, 0, 32])]);

        assert_eq!(rebuilt, want);

        let reloaded = from_goxl_file(&rebuilt).unwrap();

        assert_eq!(reloaded.ext(), &expected);
    }

    /// A voxel resample onto a grid moves the stamps as a remap onto that
    /// grid does.
    #[test]
    fn a_voxel_resample_moves_the_stamps_like_a_remap() {
        let mut remapped = from_goxl_file(&placed_blocks_file()).unwrap();

        remapped
            .remap_object_voxels(object_id(1), TyVector3U32::new(16, 16, 18), |p| {
                p.as_ivec3()
            })
            .unwrap();

        let mut resampled = from_goxl_file(&placed_blocks_file()).unwrap();

        resampled
            .resample_object_voxels(object_id(1), TyVector3U32::new(16, 16, 18), |p| {
                (p.z < 16).then_some(p)
            })
            .unwrap();

        assert_eq!(resampled.ext(), remapped.ext());
        assert_eq!(
            resampled.ext().layers[&node_id(1)].placements,
            [placement(1, [0, 14, 0])]
        );
    }

    /// Each setter moves the stamps it affects by as much as the stamped box
    /// moved. A children change stamps a new object once and drops a removed
    /// one.
    #[test]
    fn setters_move_the_stamps_they_affect() {
        let mut main = from_goxl_file(&placed_blocks_file()).unwrap();

        // Y-up `(1, 2, 3)` is Z-up `[1, -3, 2]`.
        main.set_hierarchy_node_transform(
            node_id(0),
            TyTransformF64::from_translation(TyVector3F64::new(1.0, 2.0, 3.0)),
        )
        .unwrap();

        main.set_object_origin(object_id(2), TyVector3I32::new(0, 1, -16))
            .unwrap();

        // Two more cells of depth lower the stamp two on Goxel's `y`.
        main.remap_object_voxels(object_id(1), TyVector3U32::new(16, 16, 18), |p| {
            p.as_ivec3()
        })
        .unwrap();

        let placements =
            |main: &GoxlVoxMain, index: u32| main.ext().layers[&node_id(index)].placements.clone();

        assert_eq!(
            placements(&main, 0),
            [
                placement(0, [1, -3, 2]),
                placement(1, [17, -5, 2]),
                placement(0, [33, -3, 2]),
            ]
        );

        assert_eq!(placements(&main, 1), [placement(1, [0, 14, 0])]);

        assert_eq!(
            placements(&main, 2),
            [placement(2, [0, 0, 17]), placement(2, [0, 0, 33])]
        );

        set_child_objects(&mut main, 0, vec![0]);

        set_child_objects(&mut main, 2, vec![0, 2]);

        assert_eq!(
            placements(&main, 0),
            [placement(0, [1, -3, 2]), placement(0, [33, -3, 2])]
        );

        assert_eq!(
            placements(&main, 2),
            [
                placement(0, [0, 0, 0]),
                placement(2, [0, 0, 17]),
                placement(2, [0, 0, 33]),
            ]
        );
    }

    /// A node retained after the load gets a synthesized entry on the spot:
    /// a fresh layer id, stamping the node's objects at its translation
    /// rounded to whole voxels and turned to Goxel's Z-up axes.
    #[test]
    fn a_node_retained_after_the_load_gets_a_synthesized_entry() {
        let file = placed_blocks_file();

        let mut main = from_goxl_file(&file).unwrap();

        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                name: "added".to_owned(),
                transform: TyTransformF64 {
                    position: TyVector3F64::new(3.4, -2.6, 16.0),
                    ..Default::default()
                },
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![object_id(2)],
                },
            })
            .unwrap();

        main.push_root_hierarchy_node_id(node_id).unwrap();

        // The loaded block's box spans `[-16, 0)` on `z` under its node, so
        // the stamp lands at the node's `-y` on Goxel's axes.
        assert_eq!(
            main.ext().layers[&node_id],
            synthesized_layer(4, vec![placement(2, [3, -16, -3])])
        );

        let rebuilt = to_goxl_file(&main).unwrap();

        let mut want = file;

        want.layers
            .push(stamping_layer("added", 4, &[(2, [3, -16, -3])]));

        assert_eq!(rebuilt, want);
    }

    /// Moving the last block to the front changes no id, so each layer still
    /// stamps the object it did, at its new listing index.
    #[test]
    fn a_moved_object_keeps_each_layers_block() {
        let file = placed_blocks_file();

        let mut main = from_goxl_file(&file).unwrap();

        main.move_object(object_id(2), 0).unwrap();

        let rebuilt = to_goxl_file(&main).unwrap();

        let mut want = file;

        want.blocks.rotate_right(1);

        want.layers[0] = stamping_layer(
            "keep",
            1,
            &[(1, [0, 0, 0]), (2, [16, 0, 0]), (1, [32, 0, 0])],
        );

        want.layers[1] = stamping_layer("drop", 2, &[(2, [0, 16, 0])]);

        want.layers[2] = stamping_layer("tail", 3, &[(0, [0, 0, 16]), (0, [0, 0, 32])]);

        assert_eq!(rebuilt, want);
    }

    /// Releasing a layer that another layer clones would leave the clone's
    /// `base_id` dangling. The release is refused and nothing changes. The
    /// clone releases first, then the base.
    #[test]
    fn releasing_a_cloned_base_layer_is_refused() {
        let file = sample_file();

        let mut main = from_goxl_file(&file).unwrap();

        main.set_root_hierarchy_node_ids(vec![node_id(2)]).unwrap();

        assert!(matches!(
            main.release_hierarchy_node(node_id(0)),
            Err(VoxError::Ext { .. })
        ));

        assert!(main.hierarchy_node(node_id(0)).is_some());

        assert_eq!(main.ext().layers.len(), 3);

        main.release_hierarchy_node(node_id(1)).unwrap();

        main.release_hierarchy_node(node_id(0)).unwrap();

        assert_eq!(main.ext().layers.len(), 1);

        assert_eq!(
            to_goxl_file(&main).unwrap().layers,
            vec![file.layers[2].clone()]
        );
    }

    /// An ext out of step with the hierarchy is malformed. The writer errors
    /// instead of stamping what the state does not place or cloning a layer
    /// the file lacks.
    #[test]
    fn an_ext_out_of_step_with_its_listings_errors() {
        let file = placed_blocks_file();

        let mut main = from_goxl_file(&file).unwrap();

        main.ext_mut().layers.remove(&node_id(2));

        assert!(to_goxl_file(&main).is_err());

        let mut main = from_goxl_file(&file).unwrap();

        main.ext_mut()
            .layers
            .get_mut(&node_id(1))
            .unwrap()
            .placements
            .push(placement(2, [0, 0, 0]));

        assert!(to_goxl_file(&main).is_err());

        let mut main = from_goxl_file(&file).unwrap();

        main.ext_mut().layers.get_mut(&node_id(1)).unwrap().base_id = 9;

        assert!(to_goxl_file(&main).is_err());
    }

    #[test]
    fn an_unknown_shape_or_a_mis_sized_preview_errors() {
        let mut main = from_goxl_file(&sample_file()).unwrap();

        main.ext_mut().layers.get_mut(&node_id(0)).unwrap().shape = Some("pyramid".to_owned());

        assert!(to_goxl_file(&main).is_err());

        let mut main = from_goxl_file(&sample_file()).unwrap();

        main.ext_mut().preview.as_mut().unwrap().pixels.pop();

        assert!(to_goxl_file(&main).is_err());
    }

    /// An object larger than a block cannot be one block. The writer errors
    /// instead of truncating it. `to_goxl_vox_main` retiles such a scene.
    #[test]
    fn an_object_larger_than_a_block_errors() {
        let mut main = from_goxl_file(&GoxlFile::default()).unwrap();

        let object_id = main
            .retain_object(VoxObject::new("wide".to_owned(), TyVector3U32::new(17, 1, 1)).unwrap())
            .unwrap();

        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![object_id],
                },
                ..Default::default()
            })
            .unwrap();

        main.push_root_hierarchy_node_id(node_id).unwrap();

        assert!(to_goxl_file(&main).is_err());
    }

    #[cfg(feature = "codec")]
    mod codec {
        use super::*;
        use crate::codec::{from_goxl_bytes, to_goxl_bytes};
        use goxl_codec::DependenciesImpl;

        #[test]
        fn round_trips_through_goxl_bytes() {
            let file = sample_file();

            let main = from_goxl_file(&file).unwrap();

            let bytes = to_goxl_bytes(&DependenciesImpl, &main).unwrap();

            let reloaded = from_goxl_bytes(&DependenciesImpl, &bytes).unwrap();

            assert_eq!(to_goxl_file(&reloaded).unwrap(), file);
        }
    }
}
