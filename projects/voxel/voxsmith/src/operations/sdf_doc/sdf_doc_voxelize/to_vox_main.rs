use crate::{
    Error, Result,
    operations::sdf_doc::{
        ObjectCells, PlaceFrame, PlaceNode, SdfPlace, SdfSampling, assemble_vox_main, fill_cells,
        material_clarities, node_transform, placed_nodes,
    },
    utilities::{FillMode, FlattenMode},
};
use branded_id::U32Id;
use sdfcore::{BSdfMaterial, SdfMain};
use std::collections::HashMap;
use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3I32};
use voxcore::{VoxMain, VoxObject};

/// The voxj document of the model `main` and its grids in `sampling`, by model
/// evaluation. The document flattens as the grids were sampled, keeps the
/// cells `fill_mode` keeps, and carries the model's clips. Errors on a part
/// whose places cannot share one node, on a flipbook frame that keeps no cell,
/// and on a palette track that drives no material a cell holds.
pub fn to_vox_main(main: &SdfMain, sampling: &SdfSampling, fill_mode: FillMode) -> Result<VoxMain> {
    let clarities = material_clarities(main.state(), &sampling.materials);
    let cells_of = |grid_index: usize| -> Vec<LiveCell> {
        fill_cells(&sampling.grids[grid_index], fill_mode, &clarities).collect()
    };

    let (objects, nodes) = match sampling.flatten {
        FlattenMode::None => placed(sampling, &cells_of)?,
        FlattenMode::Nodes | FlattenMode::Objects => flattened(sampling, &cells_of)?,
    };

    assemble_vox_main(
        main.state(),
        objects,
        &nodes,
        &sampling.materials,
        sampling.voxel_size,
    )
}

/// A live cell's lattice index beside its material.
type LiveCell = (TyVector3I32, U32Id<BSdfMaterial>);

/// The objects and nodes of each part under the frame `sampling` was sampled
/// in, where `cells_of` gives the kept cells of a grid. A part writes one node
/// for all its places, under each parent's node. Errors on a part whose places
/// cannot share one node and on a flipbook frame that keeps no cell.
fn placed(
    sampling: &SdfSampling,
    cells_of: &impl Fn(usize) -> Vec<LiveCell>,
) -> Result<(Vec<ObjectCells>, Vec<PlaceNode>)> {
    let mut objects = Vec::new();
    let mut grid_objects: HashMap<usize, Option<usize>> = HashMap::new();

    let nodes = placed_nodes(
        &sampling.places,
        sampling.frame,
        sampling.voxel_size,
        |index, lattice_offset| {
            let place = &sampling.places[index];
            let name = place.path.last().expect("a place has a part");
            let mut object_indices = Vec::with_capacity(place.grid_indices.len());

            for (frame, &grid_index) in place.grid_indices.iter().enumerate() {
                let object_index = *grid_objects.entry(grid_index).or_insert_with(|| {
                    let cells = cells_of(grid_index);
                    objects.push(ObjectCells::new(name.clone(), &cells, lattice_offset)?);
                    Some(objects.len() - 1)
                });

                match object_index {
                    Some(object_index) => object_indices.push(object_index),
                    None if place.rest_frame.is_some() => return Err(empty_frame(place, frame)),
                    None => {}
                }
            }

            Ok(object_indices)
        },
    )?;

    Ok((objects, nodes))
}

/// One node for each kept place, nested under the node of the nearest kept
/// place above it, where `cells_of` gives the kept cells of a grid. Under
/// [`FlattenMode::Nodes`] the node holds an object for the place and each place
/// flattened into it. Under [`FlattenMode::Objects`] it holds one object of
/// their live cells, where a part placed later wins a cell. A flipbook's node
/// holds an object per frame under either mode. Errors on a flattened object
/// past the cell limit and on a flipbook frame that keeps no cell.
fn flattened(
    sampling: &SdfSampling,
    cells_of: &impl Fn(usize) -> Vec<LiveCell>,
) -> Result<(Vec<ObjectCells>, Vec<PlaceNode>)> {
    let frames = PlaceFrame::of_places(&sampling.places, true);

    let mut objects = Vec::new();
    let mut nodes: Vec<PlaceNode> = Vec::new();
    let mut place_nodes: HashMap<usize, usize> = HashMap::new();

    for (owner, place) in sampling.places.iter().enumerate() {
        if !frames[owner].kept {
            continue;
        }

        let name = place.path.last().expect("a place has a part").clone();
        let lattice_offset = -place.pivot / sampling.voxel_size;
        let first_object = objects.len();

        let below = || -> Vec<(&String, Vec<LiveCell>)> {
            sampling
                .places
                .iter()
                .enumerate()
                .filter(|(index, _)| frames[*index].owner == owner)
                .flat_map(|(_, place)| {
                    let part = place.path.last().expect("a place has a part");

                    place
                        .grid_indices
                        .iter()
                        .map(move |&grid_index| (part, cells_of(grid_index)))
                })
                .collect()
        };

        if place.rest_frame.is_some() {
            for (frame, &grid_index) in place.grid_indices.iter().enumerate() {
                let Some(object) =
                    ObjectCells::new(name.clone(), &cells_of(grid_index), lattice_offset)
                else {
                    return Err(empty_frame(place, frame));
                };

                objects.push(object);
            }
        } else if sampling.flatten == FlattenMode::Objects {
            let cells: Vec<LiveCell> = below().into_iter().flat_map(|(_, cells)| cells).collect();

            if let Some(object) = ObjectCells::new(name.clone(), &cells, lattice_offset) {
                let volume = VoxObject::volume_of(object.size);

                if volume > VoxObject::MAX_GRID_CELLS {
                    return Err(Error::invalid(format!(
                        "{}: flattened object must hold at most {} cells, not {volume}",
                        place.path.join("/"),
                        VoxObject::MAX_GRID_CELLS,
                    )));
                }

                objects.push(object);
            }
        } else {
            objects.extend(below().into_iter().filter_map(|(part, cells)| {
                ObjectCells::new(part.clone(), &cells, lattice_offset)
            }));
        }

        let (parent, transform) = match place.parent {
            Some(parent) => {
                let holder = frames[parent].owner;
                let to_kept = frames[owner].to_kept;

                (
                    Some(place_nodes[&holder]),
                    TyTransformF64 {
                        position: (to_kept.position + to_kept.rotation * place.pivot
                            - sampling.places[holder].pivot)
                            / sampling.voxel_size,
                        rotation: to_kept.rotation,
                        ..TyTransformF64::IDENTITY
                    },
                )
            }

            None => (
                None,
                node_transform(&sampling.places, sampling.voxel_size, place),
            ),
        };

        let node_index = nodes.len();

        if let Some(parent) = parent {
            nodes[parent].child_indices.push(node_index);
        }

        place_nodes.insert(owner, node_index);
        nodes.push(PlaceNode {
            node_id: place.node_id,
            name,
            root: parent.is_none(),
            child_indices: Vec::new(),
            transform,
            above: place.parent.map_or(TyQuaternionF64::IDENTITY, |parent| {
                frames[parent].sampling().rotation
            }),
            object_indices: (first_object..objects.len()).collect(),
            rest_frame: place.rest_frame,
            lattice_offset,
        });
    }

    Ok((objects, nodes))
}

/// The error for the frame at `frame` of the flipbook at `place`, which keeps
/// no cell.
fn empty_frame(place: &SdfPlace, frame: usize) -> Error {
    Error::invalid(format!(
        "{}: flipbook frame {frame} must keep a cell",
        place.path.join("/")
    ))
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        Result,
        dependencies::DependenciesImpl,
        operations::sdf_doc::{
            SdfSampleOptions, add, at_size, carve, cuboid, flipbook_main, parts_main, sample,
            shared_leaf_main, single_part_main, to_vox_main,
        },
        utilities::{FillMode, FlattenMode, VoxelFrame},
    };
    use branded_id::{IdVec, U32Id};
    use sdfcore::{
        SdfAxisRotation, SdfHierarchyNode, SdfHierarchyNodeKind, SdfMain, SdfMaterial, SdfObject,
        SdfProperty, SdfPropertyValue, SdfState, SdfStep, SdfStepMaterial,
    };
    use ty_math::{TyAxis3, TyVector3F64};
    use voxcore::{BVoxHierarchyNode, BVoxObject, VoxHierarchyNodeKind, VoxMain};

    /// The document of `main` sampled at one meter per voxel under `frame`,
    /// which must be valid, or the error writing it raises.
    fn try_write(
        main: &SdfMain,
        frame: VoxelFrame,
        fill_mode: FillMode,
        flatten: FlattenMode,
    ) -> Result<VoxMain> {
        let options = SdfSampleOptions {
            frame,
            flatten,
            ..at_size(1.0)
        };
        let sampling = sample(&DependenciesImpl, main, &options).unwrap();

        to_vox_main(main, &sampling, fill_mode)
            .inspect(|document| assert_eq!(document.validate(), Ok(())))
    }

    /// The document of `main` sampled at one meter per voxel under the world
    /// frame, keeping every live cell.
    fn world(main: &SdfMain, flatten: FlattenMode) -> VoxMain {
        try_write(main, VoxelFrame::World, FillMode::Solid, flatten).unwrap()
    }

    /// Each node in id order with its position, scale, and child nodes and
    /// child objects, or a flipbook's frames.
    fn nodes(document: &VoxMain) -> Vec<String> {
        let node_names = |node_ids: &[U32Id<BVoxHierarchyNode>]| -> Vec<String> {
            node_ids
                .iter()
                .map(|id| document.hierarchy_node(*id).unwrap().name.clone())
                .collect()
        };

        let object_names = |object_ids: &[U32Id<BVoxObject>]| -> Vec<String> {
            object_ids
                .iter()
                .map(|id| document.object(*id).unwrap().name().to_owned())
                .collect()
        };

        document
            .iter_hierarchy_nodes()
            .map(|(_, node)| {
                let position = node.transform.position;

                let contents = match &node.kind {
                    VoxHierarchyNodeKind::Node {
                        child_node_ids,
                        child_object_ids,
                    } => format!(
                        "nodes {:?}, objects {:?}",
                        node_names(child_node_ids),
                        object_names(child_object_ids)
                    ),

                    VoxHierarchyNodeKind::Flipbook {
                        rest_frame,
                        frame_ids,
                    } => format!(
                        "frames {:?} resting on {rest_frame}",
                        object_names(frame_ids)
                    ),
                };

                format!(
                    "{} at [{}, {}, {}] by {}: {contents}",
                    node.name, position.x, position.y, position.z, node.transform.scale.x
                )
            })
            .collect()
    }

    /// Each object in id order with its origin, bounds, and live voxels.
    fn objects(document: &VoxMain) -> Vec<String> {
        document
            .iter_objects()
            .map(|(_, object)| {
                let origin = object.origin();
                let bounds = object.bounds();

                format!(
                    "{} from [{}, {}, {}] across {}x{}x{}: {} voxels",
                    object.name(),
                    origin.x,
                    origin.y,
                    origin.z,
                    bounds.x,
                    bounds.y,
                    bounds.z,
                    object.live_count()
                )
            })
            .collect()
    }

    #[test]
    fn each_part_writes_its_object_under_a_node_at_its_pivot() {
        let document = world(&parts_main(), FlattenMode::None);

        assert_eq!(
            nodes(&document),
            [
                r#"model at [0, 0, 0] by 1: nodes ["lid", "pebble"], objects ["model"]"#,
                r#"lid at [2, 2, 2] by 1: nodes [], objects ["lid"]"#,
                r#"pebble at [6, 0, 0] by 1: nodes [], objects ["pebble"]"#,
            ]
        );
        assert_eq!(
            objects(&document),
            [
                "model from [0, 0, 0] across 4x2x4: 32 voxels",
                "lid from [-1, 0, -1] across 2x1x2: 4 voxels",
                "pebble from [0, 0, 0] across 1x1x1: 1 voxels",
            ]
        );
        assert_eq!(document.root_hierarchy_node_ids(), [U32Id::from_u32(0)]);
    }

    #[test]
    fn a_flipbook_writes_a_flipbook_node_with_an_object_per_frame() {
        let document = world(&flipbook_main(), FlattenMode::None);

        assert_eq!(
            nodes(&document),
            [
                r#"model at [0, 0, 0] by 1: nodes ["lid", "pebble"], objects ["model"]"#,
                r#"lid at [2, 2, 2] by 1: nodes [], objects ["lid"]"#,
                r#"pebble at [6, 0, 0] by 1: frames ["pebble", "pebble"] resting on 1"#,
            ]
        );
        assert_eq!(
            objects(&document)[2..],
            [
                "pebble from [0, 0, 0] across 1x1x1: 1 voxels",
                "pebble from [0, 0, 0] across 2x1x1: 2 voxels",
            ]
        );
    }

    #[test]
    fn a_flipbook_off_the_lattice_sits_under_its_part_s_node() {
        let mut state = flipbook_main().into_state();

        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].pivot =
            TyVector3F64::new(6.5, 0.0, 0.0);

        let document = world(&SdfMain::new(state).unwrap(), FlattenMode::None);

        assert_eq!(
            nodes(&document)[2..],
            [
                r#"pebble at [6.5, 0, 0] by 1: nodes ["voxels"], objects []"#,
                r#"voxels at [0.5, 0, 0] by 1: frames ["pebble", "pebble"] resting on 1"#,
            ]
        );
    }

    #[test]
    fn flattening_keeps_a_flipbook_s_node_and_each_frame_s_object() {
        for flatten in [FlattenMode::Nodes, FlattenMode::Objects] {
            let document = world(&flipbook_main(), flatten);

            assert_eq!(
                nodes(&document)[1..],
                [r#"pebble at [6, 0, 0] by 1: frames ["pebble", "pebble"] resting on 1"#]
            );
        }
    }

    #[test]
    fn a_flipbook_frame_keeping_no_cell_errors() {
        let mut state = flipbook_main().into_state();

        state.steps[U32Id::from_u32(2).to_usize_id()] = carve("pebble", 2);

        let main = SdfMain::new(state).unwrap();

        for flatten in [FlattenMode::None, FlattenMode::Objects] {
            assert_eq!(
                try_write(&main, VoxelFrame::World, FillMode::Solid, flatten)
                    .unwrap_err()
                    .to_string(),
                "model/pebble: flipbook frame 0 must keep a cell"
            );
        }
    }

    #[test]
    fn a_shared_part_writes_one_node_and_voxels_node_under_each_parent() {
        let document = world(&shared_leaf_main(2.0), FlattenMode::None);

        // The pivot at x 0.5 sits off the lattice, so a `voxels` node places
        // the object.
        assert_eq!(
            nodes(&document),
            [
                r#"model at [0.5, 0, 0] by 1: nodes ["a", "b"], objects []"#,
                r#"a at [2, 0, 0] by 1: nodes ["leaf"], objects []"#,
                r#"leaf at [0, 0, 0] by 1: nodes ["voxels"], objects []"#,
                r#"voxels at [0.5, 0, 0] by 1: nodes [], objects ["leaf"]"#,
                r#"b at [0, 2, 0] by 1: nodes ["leaf"], objects []"#,
            ]
        );
        assert_eq!(
            objects(&document),
            ["leaf from [-1, 0, 0] across 1x1x1: 1 voxels"]
        );
    }

    #[test]
    fn a_part_errors_unless_its_places_can_share_one_node() {
        let error = |main: &SdfMain| {
            try_write(main, VoxelFrame::World, FillMode::Solid, FlattenMode::None)
                .unwrap_err()
                .to_string()
        };

        assert_eq!(
            error(&shared_leaf_main(0.25)),
            "model/b/leaf: part must sit a whole number of voxels from model/a/leaf, not \
             [-2, 0.25, 0] voxels; give it whole-voxel offsets, sample under the local frame, \
             or build a fresh part for each place"
        );

        let mut state = shared_leaf_main(2.0).into_state();
        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].pivot = TyVector3F64::ZERO;
        assert_eq!(
            error(&SdfMain::new(state).unwrap()),
            "model/b/leaf: part must sit [0.5, 0, 0] from its parent's pivot as at \
             model/a/leaf, not [0, 0, 0]; give its parents one pivot or build a fresh part for \
             each place"
        );
    }

    #[test]
    fn the_local_frame_shares_a_part_off_the_lattice() {
        let local = try_write(
            &shared_leaf_main(0.25),
            VoxelFrame::Local,
            FillMode::Solid,
            FlattenMode::None,
        )
        .unwrap();

        assert_eq!(
            nodes(&local)[2..],
            [
                r#"leaf at [0, 0, 0] by 1: nodes ["voxels"], objects []"#,
                r#"voxels at [0.5, 0, 0] by 1: nodes [], objects ["leaf"]"#,
                r#"b at [0, 0.25, 0] by 1: nodes ["leaf"], objects []"#,
            ]
        );
        assert_eq!(
            objects(&local),
            ["leaf from [-1, 0, 0] across 1x1x1: 1 voxels"]
        );
    }

    /// `parts_main` with the lid rotated 90 degrees about y, then 90 about x.
    fn rotated_lid_main() -> SdfMain {
        let mut state = parts_main().into_state();
        state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].rotation = vec![
            SdfAxisRotation {
                axis: TyAxis3::Y,
                degrees: 90.0,
            },
            SdfAxisRotation {
                axis: TyAxis3::X,
                degrees: 90.0,
            },
        ];

        SdfMain::new(state).unwrap()
    }

    #[test]
    fn a_part_node_takes_the_part_rotation_in_order_on_the_parent_axes() {
        let document = world(&rotated_lid_main(), FlattenMode::None);

        let (_, lid) = document
            .iter_hierarchy_nodes()
            .find(|(_, node)| node.name == "lid")
            .unwrap();
        let rotation = lid.transform.rotation;

        // The rotation about y carries +x onto -z, and the rotation about x then
        // carries -z onto +y.
        assert!((rotation * TyVector3F64::X).abs_diff_eq(TyVector3F64::Y, 1e-12));
        assert_eq!(lid.transform.position, TyVector3F64::splat(2.0));
    }

    #[test]
    fn flattening_samples_a_rotated_part_at_its_pose_on_the_root_part_grid() {
        let document = world(&rotated_lid_main(), FlattenMode::Nodes);

        // The turns carry the lid's 2x1x2 box from [1, 2, 1] about the pivot
        // [2, 2, 2] onto x and y 1 to 3 and z 2 to 3.
        assert_eq!(
            objects(&document)[1],
            "lid from [1, 1, 2] across 2x2x1: 4 voxels"
        );
    }

    #[test]
    fn a_flattened_joint_keeps_its_node_and_its_own_grid() {
        let mut state = rotated_lid_main().into_state();
        let SdfHierarchyNodeKind::Node { joint, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].kind
        else {
            unreachable!("the lid is a plain part");
        };
        *joint = true;
        let main = SdfMain::new(state).unwrap();

        let unflattened = world(&main, FlattenMode::None);

        for flatten in [FlattenMode::Nodes, FlattenMode::Objects] {
            let document = world(&main, flatten);
            let lid = |document: &VoxMain| {
                let (_, lid) = document
                    .iter_hierarchy_nodes()
                    .find(|(_, node)| node.name == "lid")
                    .unwrap();
                lid.transform
            };

            assert_eq!(lid(&document), lid(&unflattened), "{flatten:?}");
            assert!(
                objects(&document)
                    .contains(&"lid from [-1, 0, -1] across 2x1x2: 4 voxels".to_owned()),
                "{flatten:?}"
            );
        }

        assert_eq!(
            nodes(&world(&main, FlattenMode::Objects))[0],
            r#"model at [0, 0, 0] by 1: nodes ["lid"], objects ["model"]"#
        );
    }

    #[test]
    fn flattening_nodes_keeps_each_part_object_on_the_root_part_grid() {
        let document = world(&parts_main(), FlattenMode::Nodes);

        assert_eq!(
            nodes(&document),
            [r#"model at [0, 0, 0] by 1: nodes [], objects ["model", "lid", "pebble"]"#]
        );
        assert_eq!(
            objects(&document),
            [
                "model from [0, 0, 0] across 4x2x4: 32 voxels",
                "lid from [1, 2, 1] across 2x1x2: 4 voxels",
                "pebble from [6, 0, 0] across 1x1x1: 1 voxels",
            ]
        );
    }

    #[test]
    fn flattening_objects_writes_each_root_part_as_one_object() {
        let document = world(&parts_main(), FlattenMode::Objects);

        assert_eq!(
            nodes(&document),
            [r#"model at [0, 0, 0] by 1: nodes [], objects ["model"]"#]
        );
        assert_eq!(
            objects(&document),
            ["model from [0, 0, 0] across 7x3x4: 37 voxels"]
        );
    }

    #[test]
    fn a_flattened_object_past_the_cell_limit_errors() {
        let set = |name: &str, point: f64| SdfStep::Set {
            name: name.to_string(),
            points: vec![TyVector3F64::splat(point)],
            size: 1.0,
            material: SdfStepMaterial::Material(U32Id::from_u32(0)),
        };
        let node = |name: &str, object: u32, nodes: Vec<u32>| SdfHierarchyNode {
            name: name.to_string(),
            pivot: TyVector3F64::ZERO,
            offset: TyVector3F64::ZERO,
            rotation: Vec::new(),
            kind: SdfHierarchyNodeKind::Node {
                joint: false,
                child_object_ids: vec![U32Id::from_u32(object)],
                child_node_ids: nodes.into_iter().map(U32Id::from_u32).collect(),
            },
        };

        let main = SdfMain::new(SdfState {
            materials: IdVec::from_vec(vec![SdfMaterial::Material {
                properties: Vec::new(),
            }]),
            steps: IdVec::from_vec(vec![set("near", 0.5), set("far", 600.5)]),
            objects: IdVec::from_vec(vec![
                SdfObject {
                    name: "model".to_string(),
                    step_ids: vec![U32Id::from_u32(0)],
                },
                SdfObject {
                    name: "far".to_string(),
                    step_ids: vec![U32Id::from_u32(1)],
                },
            ]),
            hierarchy_nodes: IdVec::from_vec(vec![
                node("far", 1, Vec::new()),
                node("model", 0, vec![0]),
            ]),
            root_hierarchy_node_ids: vec![U32Id::from_u32(1)],
            ..SdfState::default()
        })
        .unwrap();

        assert_eq!(
            try_write(
                &main,
                VoxelFrame::World,
                FillMode::Solid,
                FlattenMode::Objects
            )
            .unwrap_err()
            .to_string(),
            "model: flattened object must hold at most 134217728 cells, not 217081801"
        );
    }

    #[test]
    fn the_surface_fill_keeps_the_cells_with_an_empty_face_neighbor() {
        let main = single_part_main(vec![cuboid([0.0; 3], [3.0; 3])], vec![add("block", 0, 0)]);

        for (fill_mode, voxels) in [(FillMode::Solid, 27), (FillMode::Surface, 26)] {
            let document =
                try_write(&main, VoxelFrame::World, fill_mode, FlattenMode::None).unwrap();
            let (_, object) = document.iter_objects().next().unwrap();
            assert_eq!(object.live_count(), voxels);
        }
    }

    #[test]
    fn the_surface_fill_keeps_an_opaque_cell_seen_through_water() {
        // A rock at the center of a 5x5x5 water block.
        let mut state = single_part_main(
            vec![cuboid([0.0; 3], [5.0; 3]), cuboid([2.0; 3], [3.0; 3])],
            vec![add("water", 0, 1), add("rock", 1, 0)],
        )
        .state()
        .clone();
        state.materials[U32Id::from_u32(1).to_usize_id()] = SdfMaterial::Material {
            properties: vec![SdfProperty {
                name: "transmission".to_string(),
                value: SdfPropertyValue::Float(1.0),
            }],
        };
        let main = SdfMain::new(state).unwrap();

        // The 98 shell cells and the rock stay, and the water around the rock
        // goes.
        for (fill_mode, voxels) in [(FillMode::Solid, 125), (FillMode::Surface, 99)] {
            let document =
                try_write(&main, VoxelFrame::World, fill_mode, FlattenMode::None).unwrap();
            let (_, object) = document.iter_objects().next().unwrap();
            assert_eq!(object.live_count(), voxels);
        }
    }

    #[test]
    fn the_palette_merges_identical_materials_and_binds_the_custom_properties_last() {
        let document = world(&parts_main(), FlattenMode::None);
        let (palette_id, palette) = document.iter_palettes().next().unwrap();

        let names: Vec<&str> = palette
            .iter_properties()
            .map(|(_, property)| property.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "baseColor",
                "metallic",
                "roughness",
                "emissiveColor",
                "emissiveStrength",
                "occlusionStrength",
                "ior",
                "transmission",
                "tag",
            ]
        );

        let tag_id = palette.property_id_by_name("tag").unwrap();
        let tags: Vec<String> = palette
            .iter_materials()
            .map(|material_id| {
                let (value_pool, value_id) = document
                    .material_value(palette_id, material_id, tag_id)
                    .unwrap();
                value_pool
                    .string_values()
                    .unwrap()
                    .get(value_id)
                    .unwrap()
                    .clone()
            })
            .collect();
        assert_eq!(tags, ["", "lid"]);
    }
}
