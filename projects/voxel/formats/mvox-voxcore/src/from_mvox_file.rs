use crate::{
    Error, MVoxExt, MVoxExtCamera, MVoxExtFrame, MVoxExtLayer, MVoxExtMaterial, MVoxExtNode,
    MVoxExtNodeBody, MVoxExtShapeModel, MVoxExtUnknownChunk, MVoxVoxMain, PALETTE_COLORS, Result,
    transform_from_frames,
};
use branded_id::{IdVec, IteratorExt, U32Id};
use mvox::{
    MVoxCamera, MVoxFile, MVoxFrame, MVoxLayer, MVoxMaterial, MVoxMaterialType, MVoxModel,
    MVoxSceneNode, MVoxSceneNodeBody,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    hash::Hash,
};
use ty_math::{TySrgbaU8, TyTransformF64, TyVector3U32};
use voxcore::{
    BVoxHierarchyNode, BVoxMaterial, BVoxObject, BVoxPalette, VoxHierarchyNode,
    VoxHierarchyNodeKind, VoxMain, VoxObject, VoxPalette, VoxValuePool,
    color::lin_srgba_f64_from_srgba_u8, material::BASE_COLOR,
};

/// MagicaVoxel's default shading token, taken by a color slot with no material.
const DEFAULT_MATERIAL_TYPE: &str = "_diffuse";

/// Reads one scalar material field, for the per-attribute value-pool build.
type ScalarField = fn(&MVoxMaterial) -> Option<f32>;

/// Loads a decoded MagicaVoxel [`MVoxFile`] into a [`MVoxVoxMain`], the inverse
/// of [`to_mvox_file`](crate::to_mvox_file()). Models become objects, the
/// 256-color palette plus the `MATL` materials become one shared palette of
/// value pools, and the `nTRN` / `nGRP` / `nSHP` scene graph becomes the
/// hierarchy nodes, one per scene node. MagicaVoxel is Z-up, so every grid and
/// transform turns onto voxcore's Y-up axes. The rest of the MagicaVoxel state,
/// such as layers, cameras, render settings, the exact per-node frames, and
/// each material's exact optional fields, becomes the ext.
///
/// Errors if:
///
/// 1. the geometry is malformed
/// 2. a material id is outside the palette range
/// 3. a scene-node reference dangles
/// 4. a transform frame's rotation byte is not a signed permutation
/// 5. a checked insertion rejects a cross-reference
pub fn from_mvox_file(file: &MVoxFile) -> Result<MVoxVoxMain> {
    let mut main = VoxMain::default();

    let palette = build_palette(&mut main, file)?;
    let palette_id = main.retain_palette(palette)?;

    let ext = mvox_ext_from_file(file, palette_id);

    for model in &file.models {
        // The model grid becomes the object's build volume, turned to Y-up;
        // it may carry empty margin around the live voxels.
        main.retain_object(build_object(model, palette_id)?.zup_to_yup())?;
    }

    // The scene graph lands as one batch: a transform node lists its child by
    // listing position, which may lie ahead of it.
    let (nodes, roots) = build_hierarchy(file)?;
    main.retain_hierarchy_nodes(nodes)?;
    main.set_root_hierarchy_node_ids(roots)?;

    Ok(main.put_ext(ext))
}

/// The ext of a read of `file`: the MagicaVoxel state with no native voxcore
/// home. Scene node `n` in stored order keys hierarchy node `n`, a model index
/// keys the object at that listing index, and a material's `MATL` id keys the
/// material of the loaded palette `palette_id`. `build_palette` checked every
/// material id against the palette range.
fn mvox_ext_from_file(file: &MVoxFile, palette_id: U32Id<BVoxPalette>) -> MVoxExt {
    let mut materials = BTreeMap::new();
    for material in &file.materials {
        let id = u32::try_from(material.id).expect("build_palette checked every material id");
        materials.insert(
            U32Id::from_u32(id),
            MVoxExtMaterial {
                material_type: material
                    .material_type
                    .as_ref()
                    .map(|material_type| material_type.token().to_owned()),
                weight: material.weight,
                rough: material.rough,
                spec: material.spec,
                ior: material.ior,
                att: material.att,
                flux: material.flux,
                extra: material.extra.0.clone(),
            },
        );
    }

    MVoxExt {
        version: file.version,
        palette_present: file.palette.is_some(),
        palette_id: Some(palette_id),
        materials,
        scene_nodes: file
            .scene_nodes
            .iter()
            .enumerate_ids()
            .map(|(node_id, node)| (node_id, node_provenance(node)))
            .collect(),
        layers: file.layers.iter().map(layer_provenance).collect(),
        render_objects: file
            .render_objects
            .iter()
            .map(|render_object| render_object.attributes.0.clone())
            .collect(),
        cameras: file.cameras.iter().map(camera_provenance).collect(),
        palette_notes: file.palette_notes.clone(),
        index_map: file.index_map.map(|map| map.to_vec()),
        unknown_chunks: file
            .unknown_chunks
            .iter()
            .map(|chunk| MVoxExtUnknownChunk {
                id: chunk.id,
                content: chunk.content.clone(),
                children: chunk.children.clone(),
            })
            .collect(),
    }
}

/// The ext entry for one scene node.
fn node_provenance(node: &MVoxSceneNode) -> MVoxExtNode {
    MVoxExtNode {
        id: node.id,
        hidden: node.attributes.hidden,
        attr_extra: node.attributes.extra.0.clone(),
        body: match &node.body {
            MVoxSceneNodeBody::Transform(transform) => MVoxExtNodeBody::Transform {
                layer: transform.layer,
                frames: transform.frames.iter().map(frame_provenance).collect(),
            },

            MVoxSceneNodeBody::Group(_) => MVoxExtNodeBody::Group,

            MVoxSceneNodeBody::Shape(shape) => MVoxExtNodeBody::Shape {
                models: shape
                    .models
                    .iter()
                    .map(|model| MVoxExtShapeModel {
                        object: U32Id::from_u32(model.model),
                        frame_index: model.frame_index,
                        extra: model.extra.0.clone(),
                    })
                    .collect(),
            },
        },
    }
}

/// The ext provenance for one transform-node frame.
fn frame_provenance(frame: &MVoxFrame) -> MVoxExtFrame {
    MVoxExtFrame {
        rotation: frame.rotation.0,
        translation: frame.translation,
        frame_index: frame.frame_index,
        extra: frame.extra.0.clone(),
    }
}

/// The ext provenance for one layer.
fn layer_provenance(layer: &MVoxLayer) -> MVoxExtLayer {
    MVoxExtLayer {
        id: layer.id,
        name: layer.name.clone(),
        hidden: layer.hidden,
        extra: layer.extra.0.clone(),
    }
}

/// The ext provenance for one camera.
fn camera_provenance(camera: &MVoxCamera) -> MVoxExtCamera {
    MVoxExtCamera {
        id: camera.id,
        mode: camera.mode.clone(),
        focus: camera.focus,
        angle: camera.angle,
        radius: camera.radius,
        frustum: camera.frustum,
        fov: camera.fov,
        extra: camera.extra.0.clone(),
    }
}

/// Builds the shared palette: one material per color index `0..=255`, so a
/// material's index is its color index. `baseColor` binds a color
/// value pool; with materials, `type` and the six scalar fields bind their own
/// value pools. An absent field or a NaN takes a default, since a value pool
/// holds no null and a float value pool rejects NaN; the infinities carry
/// across, and the exact optionals ride in the ext. Errors on a material id
/// outside `0..=255` or a duplicate id.
fn build_palette(main: &mut VoxMain<()>, file: &MVoxFile) -> Result<VoxPalette> {
    let colors = file.resolved_palette().colors;
    let has_materials = !file.materials.is_empty();

    let mut material_by_id: HashMap<i32, &MVoxMaterial> =
        HashMap::with_capacity(file.materials.len());
    for material in &file.materials {
        if material.id < 0 || material.id as usize >= PALETTE_COLORS {
            return Err(Error::invalid(format!(
                "material id {} is outside the palette index range 0..={}",
                material.id,
                PALETTE_COLORS - 1
            )));
        }
        if material_by_id.insert(material.id, material).is_some() {
            return Err(Error::invalid(format!(
                "material id {} is declared more than once",
                material.id
            )));
        }
    }

    let mut palette = VoxPalette::default();

    let color_bytes: Vec<[u8; 4]> = colors.iter().map(|c| [c.r, c.g, c.b, c.a]).collect();
    let (distinct_colors, color_indices) = intern(&color_bytes, |&color| color);
    let color_value_pool_id = main.retain_value_pool(
        VoxValuePool::vec_4_float(
            distinct_colors
                .iter()
                .map(|&color| <[f64; 4]>::from(lin_srgba_f64_from_srgba_u8(TySrgbaU8::from(color))))
                .collect(),
        )
        .expect("byte-derived components are finite and the palette is non-empty"),
    );
    palette
        .retain_property(BASE_COLOR.to_owned(), color_value_pool_id)
        .expect("the property names are distinct");

    // The scalars are custom MagicaVoxel attributes, so the glTF vocabulary
    // range check does not reach them.
    let mut attribute_indices: Vec<Vec<u32>> = Vec::new();
    if has_materials {
        const SCALARS: [(&str, ScalarField); 6] = [
            ("weight", |m| m.weight),
            ("rough", |m| m.rough),
            ("spec", |m| m.spec),
            ("ior", |m| m.ior),
            ("att", |m| m.att),
            ("flux", |m| m.flux),
        ];

        let types: Vec<String> = (0..PALETTE_COLORS)
            .map(|index| {
                material_by_id
                    .get(&(index as i32))
                    .copied()
                    .and_then(|material| material.material_type.as_ref())
                    .map_or(DEFAULT_MATERIAL_TYPE, MVoxMaterialType::token)
                    .to_owned()
            })
            .collect();
        let (distinct_types, type_indices) = intern(&types, |token| token.clone());
        let type_value_pool_id = main.retain_value_pool(VoxValuePool::string(distinct_types));
        palette
            .retain_property("type".to_owned(), type_value_pool_id)
            .expect("the property names are distinct");
        attribute_indices.push(type_indices);

        for (name, read) in SCALARS {
            let values: Vec<f64> = (0..PALETTE_COLORS)
                .map(|index| {
                    material_by_id
                        .get(&(index as i32))
                        .copied()
                        .and_then(read)
                        // The codec accepts a NaN, which no float value pool
                        // holds, so it defaults. The infinities the wire
                        // spells carry across.
                        .filter(|value| !value.is_nan())
                        .map_or(0.0, |value| value as f64)
                })
                .collect();
            let (distinct, indices) = intern(&values, |value| value.to_bits());
            let value_pool_id = main.retain_value_pool(
                VoxValuePool::float(distinct)
                    .expect("the scalars are finite and every palette cell yields one"),
            );
            palette
                .retain_property(name.to_owned(), value_pool_id)
                .expect("the property names are distinct");
            attribute_indices.push(indices);
        }
    }

    for index in 0..PALETTE_COLORS {
        let mut value_ids = vec![U32Id::from_u32(color_indices[index])];
        for column in &attribute_indices {
            value_ids.push(U32Id::from_u32(column[index]));
        }
        palette
            .retain_material(value_ids)
            .expect("one value id per property");
    }

    Ok(palette)
}

/// Deduplicates `values` in first-seen order, returning the distinct list and
/// each input's index into it. `key` is a value's dedup key.
fn intern<T: Clone, K: Eq + Hash>(values: &[T], key: impl Fn(&T) -> K) -> (Vec<T>, Vec<u32>) {
    let mut distinct: Vec<T> = Vec::new();
    let mut index_of: HashMap<K, u32> = HashMap::new();
    let indices = values
        .iter()
        .map(|value| {
            *index_of.entry(key(value)).or_insert_with(|| {
                let index = distinct.len() as u32;
                distinct.push(value.clone());
                index
            })
        })
        .collect();
    (distinct, indices)
}

/// Builds an object from a model: a dense grid sized by the model, referencing
/// the shared palette on one layer, each voxel sampling the material at its
/// color index. Errors on an oversized grid or a voxel outside the model
/// bounds.
fn build_object(model: &MVoxModel, palette_id: U32Id<BVoxPalette>) -> Result<VoxObject> {
    let [size_x, size_y, size_z] = model.size;
    let mut object = VoxObject::new(String::new(), TyVector3U32::new(size_x, size_y, size_z))
        .map_err(|_| {
            Error::invalid(format!(
                "model grid {size_x}x{size_y}x{size_z} exceeds the dense limit of {} cells",
                VoxObject::MAX_GRID_CELLS
            ))
        })?;

    // The single layer is the color index.
    object
        .retain_layer(palette_id)
        .expect("a new object has no live voxels");

    for voxel in &model.voxels {
        let position = TyVector3U32::new(voxel.x as u32, voxel.y as u32, voxel.z as u32);
        let voxel_id = object.voxel_id(position).ok_or_else(|| {
            Error::invalid(format!(
                "model voxel ({}, {}, {}) lies outside its size [{size_x}, {size_y}, {size_z}]",
                voxel.x, voxel.y, voxel.z
            ))
        })?;
        object
            .retain_voxel(
                voxel_id,
                &[U32Id::<BVoxMaterial>::from_u32(voxel.color_index as u32)],
            )
            .expect("one sample for the one layer");
    }

    Ok(object)
}

/// Builds the hierarchy nodes, one per scene node in stored order, plus the
/// roots. A transform node places its single child, a group its children, and a
/// shape the objects for its models. The links are deduplicated to satisfy
/// voxcore's per-node uniqueness rule; the exact lists ride in the ext. Roots
/// are the nodes no other node lists as a child. Errors on more scene nodes
/// than the id space holds, a duplicate node id, or a dangling child reference.
fn build_hierarchy(
    file: &MVoxFile,
) -> Result<(Vec<VoxHierarchyNode>, Vec<U32Id<BVoxHierarchyNode>>)> {
    if u32::try_from(file.scene_nodes.len()).is_err() {
        return Err(Error::invalid(format!(
            "the file holds {} scene nodes, past the hierarchy node id space",
            file.scene_nodes.len()
        )));
    }

    let mut node_id_of: HashMap<i32, U32Id<BVoxHierarchyNode>> =
        HashMap::with_capacity(file.scene_nodes.len());
    for (node_id, node) in file.scene_nodes.iter().enumerate_ids() {
        if node_id_of.insert(node.id, node_id).is_some() {
            return Err(Error::invalid(format!(
                "scene node id {} is declared more than once",
                node.id
            )));
        }
    }

    let mut nodes = Vec::with_capacity(file.scene_nodes.len());
    let mut referenced: IdVec<BVoxHierarchyNode, bool> =
        IdVec::from(vec![false; file.scene_nodes.len()]);

    for node in &file.scene_nodes {
        let name = node.attributes.name.clone().unwrap_or_default();
        let vox_node = match &node.body {
            MVoxSceneNodeBody::Transform(transform) => {
                let child_id = resolve(&node_id_of, transform.child)?;
                referenced[child_id.to_usize_id()] = true;
                VoxHierarchyNode {
                    name,
                    transform: transform_from_frames(&transform.frames)?,
                    kind: VoxHierarchyNodeKind::Node {
                        child_node_ids: vec![child_id],
                        child_object_ids: Vec::new(),
                    },
                }
            }

            MVoxSceneNodeBody::Group(group) => {
                let mut child_node_ids = Vec::with_capacity(group.children.len());
                let mut seen = HashSet::new();
                for &child_id in &group.children {
                    let child_node_id = resolve(&node_id_of, child_id)?;
                    referenced[child_node_id.to_usize_id()] = true;
                    if seen.insert(child_node_id) {
                        child_node_ids.push(child_node_id);
                    }
                }
                VoxHierarchyNode {
                    name,
                    transform: TyTransformF64::default(),
                    kind: VoxHierarchyNodeKind::Node {
                        child_node_ids,
                        child_object_ids: Vec::new(),
                    },
                }
            }

            MVoxSceneNodeBody::Shape(shape) => {
                let mut child_object_ids = Vec::with_capacity(shape.models.len());
                let mut seen = HashSet::new();
                for model in &shape.models {
                    if seen.insert(model.model) {
                        child_object_ids.push(U32Id::<BVoxObject>::from_u32(model.model));
                    }
                }
                VoxHierarchyNode {
                    name,
                    transform: TyTransformF64::default(),
                    kind: VoxHierarchyNodeKind::Node {
                        child_node_ids: Vec::new(),
                        child_object_ids,
                    },
                }
            }
        };
        nodes.push(vox_node);
    }

    let roots = referenced
        .iter()
        .enumerate_ids()
        .filter(|&(_, &referenced)| !referenced)
        .map(|(node_id, _)| node_id)
        .collect();

    Ok((nodes, roots))
}

/// The hierarchy node id of the scene node with id `id`, or an error if none
/// has it.
fn resolve(
    node_id_of: &HashMap<i32, U32Id<BVoxHierarchyNode>>,
    id: i32,
) -> Result<U32Id<BVoxHierarchyNode>> {
    node_id_of.get(&id).copied().ok_or_else(|| {
        Error::invalid(format!(
            "scene node references node {id}, which does not exist"
        ))
    })
}

#[cfg(test)]
mod tests {
    use crate::from_mvox_file;
    use mvox::{
        MVoxDict, MVoxFile, MVoxFrame, MVoxMaterial, MVoxModel, MVoxNodeAttributes, MVoxRotation,
        MVoxSceneNode, MVoxSceneNodeBody, MVoxShapeModel, MVoxShapeNode, MVoxTransformNode,
        MVoxVoxel, fixtures::sample_file,
    };
    use ty_math::{TyVector3F64, TyVector3I32, TyVector3U32};

    /// A model and a transform turn onto Y-up axes: MagicaVoxel's `+y`
    /// becomes `-z`, the grid re-seats below its node, and a translation
    /// turns with the grid.
    #[test]
    fn turns_models_and_transforms_onto_y_up() {
        let file = MVoxFile {
            models: vec![MVoxModel {
                size: [1, 2, 3],
                voxels: vec![MVoxVoxel {
                    x: 0,
                    y: 1,
                    z: 2,
                    color_index: 1,
                }],
            }],
            scene_nodes: vec![
                MVoxSceneNode {
                    id: 0,
                    attributes: MVoxNodeAttributes::default(),
                    body: MVoxSceneNodeBody::Transform(MVoxTransformNode {
                        child: 1,
                        layer: -1,
                        frames: vec![MVoxFrame {
                            rotation: MVoxRotation::IDENTITY,
                            translation: [1, 2, 3],
                            frame_index: None,
                            extra: MVoxDict::default(),
                        }],
                    }),
                },
                MVoxSceneNode {
                    id: 1,
                    attributes: MVoxNodeAttributes::default(),
                    body: MVoxSceneNodeBody::Shape(MVoxShapeNode {
                        models: vec![MVoxShapeModel {
                            model: 0,
                            frame_index: None,
                            extra: MVoxDict::default(),
                        }],
                    }),
                },
            ],
            ..Default::default()
        };

        let main = from_mvox_file(&file).unwrap();

        let (_, object) = main.iter_objects().next().unwrap();

        assert_eq!(object.bounds(), TyVector3U32::new(1, 3, 2));

        assert_eq!(object.origin(), TyVector3I32::new(0, 0, -2));

        let voxel_id = object.iter_live().next().unwrap();

        assert_eq!(
            object.voxel_position(voxel_id),
            Some(TyVector3U32::new(0, 2, 0))
        );

        let (_, node) = main.iter_hierarchy_nodes().next().unwrap();

        assert_eq!(node.transform.position, TyVector3F64::new(1.0, 3.0, -2.0));
    }

    #[test]
    fn rejects_a_material_id_outside_the_palette_range() {
        let file = MVoxFile {
            materials: vec![MVoxMaterial {
                id: 300,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(from_mvox_file(&file).is_err());
    }

    #[test]
    fn rejects_a_dangling_scene_node_child() {
        let file = MVoxFile {
            scene_nodes: vec![MVoxSceneNode {
                id: 0,
                attributes: MVoxNodeAttributes::default(),
                body: MVoxSceneNodeBody::Transform(MVoxTransformNode {
                    child: 99,
                    layer: -1,
                    frames: vec![MVoxFrame::default()],
                }),
            }],
            ..Default::default()
        };
        assert!(from_mvox_file(&file).is_err());
    }

    /// `to_matrix` returns `None` for a rotation byte that is not a signed
    /// permutation, and the load returns an error instead of panicking.
    #[test]
    fn rejects_a_rotation_that_is_not_a_signed_permutation() {
        let mut file = sample_file();
        let MVoxSceneNodeBody::Transform(transform) = &mut file.scene_nodes[0].body else {
            panic!("the sample's first node is a transform");
        };
        transform.frames[0].rotation = MVoxRotation(0);
        assert!(from_mvox_file(&file).is_err());
    }

    #[test]
    fn rejects_a_voxel_outside_its_model() {
        let file = MVoxFile {
            models: vec![MVoxModel {
                size: [1, 1, 1],
                voxels: vec![MVoxVoxel {
                    x: 5,
                    y: 0,
                    z: 0,
                    color_index: 1,
                }],
            }],
            ..Default::default()
        };
        assert!(from_mvox_file(&file).is_err());
    }
}
