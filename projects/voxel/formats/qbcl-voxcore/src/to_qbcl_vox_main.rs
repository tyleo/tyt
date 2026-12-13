use crate::{QbclVoxMain, Result, fold_under_root, qbcl_ext_from_file, synthesized_qbcl_ext_node};
use qbcl::qbcl::QbclFile;
use voxcore::VoxMain;

/// Gives a bare state a synthesized [`QbclExt`](crate::QbclExt), the state
/// [`to_qbcl_file`](crate::to_qbcl_file()) writes as a file synthesized from
/// the scene. The hierarchy first takes the shape of a Qubicle scene tree: one
/// synthetic root model named `root` over every root, a node cloned per extra
/// path to it, each node at its world position, and an object no node places
/// under a node of its own at the origin. Each node then takes the entry a
/// retained node takes, with the editor defaults. The header takes the
/// defaults.
///
/// Lossy where Qubicle cannot represent the source. A model's transform
/// chunk carries no translation, so a group's placement folds into its
/// descendants. Node rotation and scale drop. A color's alpha drops because
/// a Qubicle voxel stores none.
pub fn to_qbcl_vox_main(mut main: VoxMain<()>) -> Result<QbclVoxMain> {
    fold_under_root(&mut main, "root")?;

    let nodes = main
        .iter_hierarchy_nodes()
        .map(|(node_id, node)| (node_id, synthesized_qbcl_ext_node(node)))
        .collect();

    Ok(main.put_ext(qbcl_ext_from_file(&QbclFile::default(), nodes)))
}

#[cfg(test)]
mod tests {
    use crate::{
        Error, QbclExtNodeBody, from_qbcl_file, source_state, to_qbcl_file, to_qbcl_vox_main,
    };
    use branded_id::U32Id;
    use qbcl::qbcl::{QbclFile, QbclMatrix, QbclModel, QbclNode, QbclNodeBody, QbclVoxel};
    use std::collections::BTreeSet;
    use ty_math::{TyTransformF64, TyVector3F64};
    use voxcore::{
        BVoxHierarchyNode, BVoxObject, Error as VoxError, TakenExt, VoxClip, VoxHierarchyNode,
        VoxHierarchyNodeKind, VoxMain,
    };

    /// A solid voxel in world space: `x`, `y`, `z`, and an `rgb` color.
    type WorldVoxel = (i32, i32, i32, (u8, u8, u8));

    /// The world voxels a file places: each matrix or compound grid's solid
    /// cells decoded to world coordinates and color, order-independent.
    /// Synthesis bakes the world position onto each matrix and leaves models at
    /// identity, so a cell's world coordinate is its grid coordinate plus the
    /// matrix position.
    fn world_voxels(file: &QbclFile) -> BTreeSet<WorldVoxel> {
        let mut set = BTreeSet::new();
        collect_world_voxels(&file.root, &mut set);
        set
    }

    /// Adds a node's solid world voxels to `set`, recursing into child nodes.
    fn collect_world_voxels(node: &QbclNode, set: &mut BTreeSet<WorldVoxel>) {
        match &node.body {
            QbclNodeBody::Matrix(matrix) => collect_matrix_voxels(matrix, set),

            QbclNodeBody::Model(model) => {
                for child in &model.children {
                    collect_world_voxels(child, set);
                }
            }

            QbclNodeBody::Compound(compound) => {
                collect_matrix_voxels(&compound.matrix, set);
                for child in &compound.children {
                    collect_world_voxels(child, set);
                }
            }
        }
    }

    /// Adds one matrix's solid world voxels to `set`, decoding the storage
    /// index `y + size_y * (z + size_z * x)` back to a grid coordinate.
    fn collect_matrix_voxels(matrix: &QbclMatrix, set: &mut BTreeSet<WorldVoxel>) {
        let [_, size_y, size_z] = matrix.size;
        for (index, voxel) in matrix.voxels.iter().enumerate() {
            if voxel.is_empty() {
                continue;
            }
            let index = index as u32;
            let y = index % size_y;
            let zx_index = index / size_y;
            let z = zx_index % size_z;
            let x = zx_index / size_z;
            set.insert((
                matrix.position[0] + x as i32,
                matrix.position[1] + y as i32,
                matrix.position[2] + z as i32,
                (voxel.r, voxel.g, voxel.b),
            ));
        }
    }

    /// A default state has no objects, so the writer synthesizes an empty
    /// file rooted at a childless model.
    #[test]
    fn synthesizes_an_empty_state_without_an_ext() {
        let main = to_qbcl_vox_main(VoxMain::default()).unwrap();
        let file = to_qbcl_file(&main).unwrap();
        let QbclNodeBody::Model(model) = &file.root.body else {
            panic!("synthesis roots under a model");
        };
        assert!(model.children.is_empty());
    }

    /// A bare state, such as one cross-loaded from another format, synthesizes
    /// a file: the hierarchy maps to a Qubicle scene tree whose world voxels
    /// and colors match the source, and the file reads back into a valid state
    /// with both objects.
    #[test]
    fn synthesizes_a_file_without_an_ext() {
        let main = to_qbcl_vox_main(source_state()).unwrap();
        let file = to_qbcl_file(&main).unwrap();

        let red = (0xFF, 0, 0);
        let green = (0, 0xFF, 0);
        let blue = (0, 0, 0xFF);

        // Object 0 is placed at +5x under a group, object 1 at +3y.
        assert_eq!(
            world_voxels(&file),
            BTreeSet::from([(5, 0, 0, red), (6, 0, 0, green), (0, 3, 0, blue)])
        );

        let reloaded = from_qbcl_file(&file).unwrap();
        assert_eq!(reloaded.object_count(), 2);
    }

    /// The scene folds under one root model at world positions, and every
    /// node takes an entry named for it: a model body for the root and the
    /// group, a matrix body for each object node.
    #[test]
    fn synthesizes_an_entry_per_node() {
        let main = to_qbcl_vox_main(source_state()).unwrap();

        let ext = main.ext();

        assert_eq!(ext.file_version, 2);

        assert_eq!(main.hierarchy_node_count(), 4);

        assert_eq!(ext.nodes.len(), 4);

        let node_id = |index: u32| U32Id::<BVoxHierarchyNode>::from_u32(index);

        let group = &ext.nodes[&node_id(0)];

        assert_eq!(main.hierarchy_node(node_id(0)).unwrap().name, "group");

        assert!(group.visible);

        assert_eq!(
            group.body,
            QbclExtNodeBody::Model {
                transform: QbclModel::DEFAULT_TRANSFORM.to_vec(),
            }
        );

        let wide = &ext.nodes[&node_id(1)];

        assert_eq!(main.hierarchy_node(node_id(1)).unwrap().name, "wide");

        assert_eq!(
            main.hierarchy_node(node_id(1)).unwrap().transform,
            TyTransformF64::from_translation(TyVector3F64::new(5.0, 0.0, 0.0))
        );

        assert_eq!(
            wide.body,
            QbclExtNodeBody::Matrix {
                pivot: [0.0, 0.0, 0.0],
            }
        );

        assert_eq!(main.hierarchy_node(node_id(3)).unwrap().name, "root");
    }

    /// The written tree pins the synthesized shape: the group keeps its name
    /// as a model, and each object node is a matrix at its world position.
    #[test]
    fn writes_the_synthesized_tree() {
        let main = to_qbcl_vox_main(source_state()).unwrap();

        let file = to_qbcl_file(&main).unwrap();

        let matrix = |name: &str, position: [i32; 3], voxels: Vec<QbclVoxel>| QbclNode {
            name: name.to_owned(),
            body: QbclNodeBody::Matrix(QbclMatrix {
                size: [voxels.len() as u32, 1, 1],
                position,
                pivot: [0.0, 0.0, 0.0],
                voxels,
            }),
            ..QbclNode::default()
        };

        assert_eq!(
            file.root,
            QbclNode {
                name: "root".to_owned(),
                body: QbclNodeBody::Model(QbclModel {
                    transform: QbclModel::DEFAULT_TRANSFORM,
                    children: vec![
                        QbclNode {
                            name: "group".to_owned(),
                            body: QbclNodeBody::Model(QbclModel {
                                transform: QbclModel::DEFAULT_TRANSFORM,
                                children: vec![matrix(
                                    "wide",
                                    [5, 0, 0],
                                    vec![
                                        QbclVoxel::new(0xFF, 0, 0, 0x7e & !4),
                                        QbclVoxel::new(0, 0xFF, 0, 0x7e & !2),
                                    ],
                                )],
                            }),
                            ..QbclNode::default()
                        },
                        matrix("unit", [0, 3, 0], vec![QbclVoxel::new(0, 0, 0xFF, 0x7e)]),
                    ],
                }),
                ..QbclNode::default()
            }
        );
    }

    /// An object no node places gets a node of its own at the origin, after
    /// the roots.
    #[test]
    fn places_an_unplaced_object_under_the_root() {
        let mut main = source_state();

        let unit_id = U32Id::<BVoxHierarchyNode>::from_u32(2);

        let VoxHierarchyNodeKind::Node {
            child_node_ids,
            mut child_object_ids,
        } = main.hierarchy_node(unit_id).unwrap().kind.clone()
        else {
            panic!("a node, not a flipbook")
        };

        child_object_ids.clear();

        main.set_hierarchy_node_children(unit_id, child_node_ids, child_object_ids)
            .unwrap();

        let main = to_qbcl_vox_main(main).unwrap();

        // The group, wide, the emptied unit, the object's node, and the root.
        assert_eq!(main.hierarchy_node_count(), 5);

        let [root_id] = main.root_hierarchy_node_ids() else {
            panic!("one root");
        };

        let root = main.hierarchy_node(*root_id).unwrap();

        assert_eq!(root.child_node_ids().len(), 3);

        let placed_id = root.child_node_ids()[2];

        let placed = main.hierarchy_node(placed_id).unwrap();

        assert_eq!(
            placed.child_object_ids().unwrap(),
            vec![U32Id::<BVoxObject>::from_u32(1)]
        );

        assert_eq!(placed.transform, TyTransformF64::default());

        assert_eq!(
            main.ext().nodes[&placed_id].body,
            QbclExtNodeBody::Matrix {
                pivot: [0.0, 0.0, 0.0],
            }
        );
    }

    #[test]
    fn rejects_a_flipbook() {
        let flipbook = |frame_id| VoxHierarchyNode {
            name: "flame".to_owned(),
            kind: VoxHierarchyNodeKind::Flipbook {
                rest_frame: 0,
                frame_ids: vec![frame_id],
            },
            ..VoxHierarchyNode::default()
        };

        let mut main = source_state();
        let frame_id = main.iter_objects().next().unwrap().0;
        let flipbook_id = main.retain_hierarchy_node(flipbook(frame_id)).unwrap();
        assert!(matches!(
            to_qbcl_vox_main(main),
            Err(Error::Vox(VoxError::FlipbookNode { node_id })) if node_id == flipbook_id
        ));

        let mut main = to_qbcl_vox_main(source_state()).unwrap();
        let frame_id = main.iter_objects().next().unwrap().0;
        assert!(matches!(
            main.retain_hierarchy_node(flipbook(frame_id)),
            Err(VoxError::FlipbookNode { .. })
        ));
    }

    #[test]
    fn rejects_a_clip() {
        let mut main = source_state();
        let clip_id = main.retain_clip(VoxClip::default()).unwrap();
        assert!(matches!(
            to_qbcl_vox_main(main),
            Err(Error::Vox(VoxError::Clip { clip_id: id })) if id == clip_id
        ));

        let mut main = to_qbcl_vox_main(source_state()).unwrap();
        assert!(matches!(
            main.retain_clip(VoxClip::default()),
            Err(VoxError::Clip { .. })
        ));

        let TakenExt { mut main, ext } = to_qbcl_vox_main(source_state()).unwrap().take_ext();
        let clip_id = main.retain_clip(VoxClip::default()).unwrap();
        let main = main.put_ext(ext);
        assert!(matches!(
            to_qbcl_file(&main),
            Err(Error::Vox(VoxError::Clip { clip_id: id })) if id == clip_id
        ));
    }
}
