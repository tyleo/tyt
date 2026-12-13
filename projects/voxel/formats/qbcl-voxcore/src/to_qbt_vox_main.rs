use crate::{QbtVoxMain, Result, fold_under_root, qbt_ext_from_file, synthesized_qbt_ext_node};
use qbcl::qbt::QbtFile;
use voxcore::VoxMain;

/// Gives a bare state a synthesized [`QbtExt`](crate::QbtExt), the state
/// [`to_qbt_file`](crate::to_qbt_file()) writes as a file synthesized from the
/// scene. The hierarchy first takes the shape of a Qubicle scene tree: one
/// synthetic root model over every root, a node cloned per extra path to it,
/// each node at its world position, and an object no node places under a node
/// of its own at the origin. Each node then takes the entry a retained node
/// takes. The header takes the defaults.
///
/// Lossy where Qubicle cannot represent the source. A model carries no name
/// or translation, so a group's name drops and its placement folds into its
/// descendants. Node rotation and scale drop. A color's alpha drops because a
/// Qubicle voxel stores none.
pub fn to_qbt_vox_main(mut main: VoxMain<()>) -> Result<QbtVoxMain> {
    fold_under_root(&mut main, "")?;

    let nodes = main
        .iter_hierarchy_nodes()
        .map(|(node_id, node)| (node_id, synthesized_qbt_ext_node(node)))
        .collect();

    Ok(main.put_ext(qbt_ext_from_file(&QbtFile::default(), nodes)))
}

#[cfg(test)]
mod tests {
    use crate::{Error, QbtExtNode, from_qbt_file, source_state, to_qbt_file, to_qbt_vox_main};
    use branded_id::U32Id;
    use qbcl::qbt::{QbtCompound, QbtFile, QbtMatrix, QbtModel, QbtNode, QbtVoxel};
    use std::collections::BTreeSet;
    use ty_math::{TyTransformF64, TyVector3F64};
    use voxcore::{
        BVoxHierarchyNode, Error as VoxError, TakenExt, VoxClip, VoxHierarchyNode,
        VoxHierarchyNodeKind, VoxMain,
    };

    /// A solid voxel in world space: `x`, `y`, `z`, and an `rgb` color.
    type WorldVoxel = (i32, i32, i32, (u8, u8, u8));

    /// The world voxels a file places: each matrix or compound grid's solid
    /// cells decoded to world coordinates and color, order-independent.
    /// Synthesis bakes the world position onto each matrix and leaves models at
    /// identity, so a cell's world coordinate is its grid coordinate plus the
    /// matrix position.
    fn world_voxels(file: &QbtFile) -> BTreeSet<WorldVoxel> {
        let mut set = BTreeSet::new();
        collect_world_voxels(&file.root, &mut set);
        set
    }

    /// Adds a node's solid world voxels to `set`, recursing into child nodes.
    fn collect_world_voxels(node: &QbtNode, set: &mut BTreeSet<WorldVoxel>) {
        match node {
            QbtNode::Matrix(matrix) => collect_matrix_voxels(matrix, set),

            QbtNode::Model(model) => {
                for child in &model.children {
                    collect_world_voxels(child, set);
                }
            }

            QbtNode::Compound(compound) => {
                collect_matrix_voxels(&compound.matrix, set);
                for child in &compound.children {
                    collect_world_voxels(child, set);
                }
            }

            QbtNode::Unknown(_) => {}
        }
    }

    /// Adds one matrix's solid world voxels to `set`, decoding the storage
    /// index `y + size_y * (z + size_z * x)` back to a grid coordinate.
    fn collect_matrix_voxels(matrix: &QbtMatrix, set: &mut BTreeSet<WorldVoxel>) {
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
        let main = to_qbt_vox_main(VoxMain::default()).unwrap();
        let file = to_qbt_file(&main).unwrap();
        let QbtNode::Model(model) = &file.root else {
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
        let main = to_qbt_vox_main(source_state()).unwrap();
        let file = to_qbt_file(&main).unwrap();

        let red = (0xFF, 0, 0);
        let green = (0, 0xFF, 0);
        let blue = (0, 0, 0xFF);

        // Object 0 is placed at +5x under a group, object 1 at +3y.
        assert_eq!(
            world_voxels(&file),
            BTreeSet::from([(5, 0, 0, red), (6, 0, 0, green), (0, 3, 0, blue)])
        );

        let reloaded = from_qbt_file(&file).unwrap();
        assert_eq!(reloaded.object_count(), 2);
    }

    /// The scene folds under one root model at world positions, and every
    /// node takes an entry: a model for the root and the group, a matrix for
    /// each object node.
    #[test]
    fn synthesizes_an_entry_per_node() {
        let main = to_qbt_vox_main(source_state()).unwrap();

        let ext = main.ext();

        assert_eq!(ext.version, (1, 0));

        assert_eq!(main.hierarchy_node_count(), 4);

        assert_eq!(ext.nodes.len(), 4);

        let [root_id] = main.root_hierarchy_node_ids() else {
            panic!("one root");
        };

        let root = main.hierarchy_node(*root_id).unwrap();

        assert_eq!(root.child_node_ids().len(), 2);

        let node_id = |index: u32| U32Id::<BVoxHierarchyNode>::from_u32(index);

        let matrix = QbtExtNode::Matrix {
            local_scale: [1, 1, 1],
            pivot: [0.0, 0.0, 0.0],
        };

        assert_eq!(ext.nodes[&node_id(0)], QbtExtNode::Model);

        assert_eq!(ext.nodes[&node_id(1)], matrix);

        assert_eq!(
            main.hierarchy_node(node_id(1)).unwrap().transform,
            TyTransformF64::from_translation(TyVector3F64::new(5.0, 0.0, 0.0))
        );

        assert_eq!(ext.nodes[&node_id(2)], matrix);

        assert_eq!(ext.nodes[&node_id(3)], QbtExtNode::Model);
    }

    /// The written tree pins the synthesized shape: the group becomes a
    /// nameless model, and each object node a matrix at its world position.
    #[test]
    fn writes_the_synthesized_tree() {
        let main = to_qbt_vox_main(source_state()).unwrap();

        let file = to_qbt_file(&main).unwrap();

        let matrix = |name: &str, position: [i32; 3], voxels: Vec<QbtVoxel>| {
            QbtNode::Matrix(QbtMatrix {
                name: name.to_owned(),
                position,
                local_scale: [1, 1, 1],
                pivot: [0.0, 0.0, 0.0],
                size: [voxels.len() as u32, 1, 1],
                voxels,
            })
        };

        assert_eq!(
            file.root,
            QbtNode::Model(QbtModel {
                children: vec![
                    QbtNode::Model(QbtModel {
                        children: vec![matrix(
                            "wide",
                            [5, 0, 0],
                            vec![
                                QbtVoxel::new(0xFF, 0, 0, 0x7e & !4),
                                QbtVoxel::new(0, 0xFF, 0, 0x7e & !2),
                            ],
                        )],
                    }),
                    matrix("unit", [0, 3, 0], vec![QbtVoxel::new(0, 0, 0xFF, 0x7e)]),
                ],
            })
        );
    }

    /// A node placing an object and a child takes a compound entry, and a
    /// subtree placed twice is cloned per path.
    #[test]
    fn synthesizes_a_compound_and_clones_a_shared_subtree() {
        let mut main = source_state();

        // The group also places object 1, and node 1 hangs under both roots.
        let group_id = U32Id::<BVoxHierarchyNode>::from_u32(0);

        let VoxHierarchyNodeKind::Node {
            child_node_ids,
            mut child_object_ids,
        } = main.hierarchy_node(group_id).unwrap().kind.clone()
        else {
            panic!("a node, not a flipbook")
        };

        child_object_ids.push(U32Id::from_u32(1));

        main.set_hierarchy_node_children(group_id, child_node_ids, child_object_ids)
            .unwrap();

        let unit_id = U32Id::<BVoxHierarchyNode>::from_u32(2);

        let VoxHierarchyNodeKind::Node {
            mut child_node_ids,
            child_object_ids,
        } = main.hierarchy_node(unit_id).unwrap().kind.clone()
        else {
            panic!("a node, not a flipbook")
        };

        child_node_ids.push(U32Id::from_u32(1));

        main.set_hierarchy_node_children(unit_id, child_node_ids, child_object_ids)
            .unwrap();

        let main = to_qbt_vox_main(main).unwrap();

        // The group, wide, unit, the clone of wide, and the root.
        assert_eq!(main.hierarchy_node_count(), 5);

        let ext = main.ext();

        assert!(matches!(ext.nodes[&group_id], QbtExtNode::Compound { .. }));

        let clone_id = U32Id::<BVoxHierarchyNode>::from_u32(3);

        assert!(matches!(ext.nodes[&clone_id], QbtExtNode::Matrix { .. }));

        let clone = main.hierarchy_node(clone_id).unwrap();

        assert_eq!(clone.name, "wide");

        assert_eq!(
            clone.transform,
            TyTransformF64::from_translation(TyVector3F64::new(5.0, 3.0, 0.0))
        );

        let file = to_qbt_file(&main).unwrap();

        let QbtNode::Model(root) = &file.root else {
            panic!("a model root");
        };

        let QbtNode::Compound(QbtCompound { matrix, .. }) = &root.children[0] else {
            panic!("a compound for the group");
        };

        assert_eq!(matrix.name, "group");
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
            to_qbt_vox_main(main),
            Err(Error::Vox(VoxError::FlipbookNode { node_id })) if node_id == flipbook_id
        ));

        let mut main = to_qbt_vox_main(source_state()).unwrap();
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
            to_qbt_vox_main(main),
            Err(Error::Vox(VoxError::Clip { clip_id: id })) if id == clip_id
        ));

        let mut main = to_qbt_vox_main(source_state()).unwrap();
        assert!(matches!(
            main.retain_clip(VoxClip::default()),
            Err(VoxError::Clip { .. })
        ));

        let TakenExt { mut main, ext } = to_qbt_vox_main(source_state()).unwrap().take_ext();
        let clip_id = main.retain_clip(VoxClip::default()).unwrap();
        let main = main.put_ext(ext);
        assert!(matches!(
            to_qbt_file(&main),
            Err(Error::Vox(VoxError::Clip { clip_id: id })) if id == clip_id
        ));
    }
}
