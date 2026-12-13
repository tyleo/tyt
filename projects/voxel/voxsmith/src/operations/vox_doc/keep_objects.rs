use crate::{
    Result,
    utilities::{check_nodes_unanimated, placing_nodes},
};
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{
    BVoxHierarchyNode, BVoxObject, Error as VoxError, VoxExt, VoxHierarchyNode, VoxMain,
};

/// A hierarchy-node id.
type NodeId = U32Id<BVoxHierarchyNode>;

/// An object id.
type ObjectId = U32Id<BVoxObject>;

/// Keeps only the objects in `object_ids`, releasing every other object and
/// every hierarchy node whose subtree no longer places a kept object. A
/// surviving node keeps its transform and its surviving children. Order is
/// preserved throughout: child lists, roots, and the node and object
/// listings. Palettes and value pools are untouched. The releases leave
/// holes until [`VoxMain::gc`] renumbers. Errors, changing nothing, when an
/// id is not one of the main's objects, a flipbook would keep only some of
/// its frames, or a clip drives a node that would be released.
pub fn keep_objects<T: VoxExt>(main: &mut VoxMain<T>, object_ids: &[ObjectId]) -> Result<()> {
    for &object_id in object_ids {
        if main.object(object_id).is_none() {
            return Err(VoxError::UnknownObject { object_id }.into());
        }
    }

    let kept: HashSet<ObjectId> = object_ids.iter().copied().collect();

    if let Some((node_id, _)) = main.iter_hierarchy_nodes().find(|(_, node)| {
        let frame_ids = node.placed_object_ids();

        node.child_object_ids().is_none()
            && frame_ids.iter().any(|frame_id| kept.contains(frame_id))
            && !frame_ids.iter().all(|frame_id| kept.contains(frame_id))
    }) {
        return Err(VoxError::FlipbookNode { node_id }.into());
    }

    let alive = placing_nodes(main, &kept);

    let dead: HashSet<NodeId> = main
        .iter_hierarchy_nodes()
        .map(|(node_id, _)| node_id)
        .filter(|node_id| !alive.contains(node_id))
        .collect();

    check_nodes_unanimated(main, &dead)?;

    let nodes: Vec<(NodeId, VoxHierarchyNode)> = main
        .iter_hierarchy_nodes()
        .map(|(node_id, node)| (node_id, node.clone()))
        .collect();

    // A dead root has to leave the roots before it can be released.
    let root_ids: Vec<NodeId> = main
        .root_hierarchy_node_ids()
        .iter()
        .copied()
        .filter(|root_id| alive.contains(root_id))
        .collect();

    main.set_root_hierarchy_node_ids(root_ids)?;

    // A surviving node drops its dead child nodes and dropped objects. A dead
    // node is emptied because a listed child cannot be released. After this
    // pass nothing references a dead node or a dropped object.
    for (node_id, node) in &nodes {
        let Some(old_child_object_ids) = node.child_object_ids() else {
            continue;
        };

        let (child_node_ids, child_object_ids) = if alive.contains(node_id) {
            (
                node.child_node_ids()
                    .iter()
                    .copied()
                    .filter(|child_id| alive.contains(child_id))
                    .collect(),
                old_child_object_ids
                    .iter()
                    .copied()
                    .filter(|child_id| kept.contains(child_id))
                    .collect(),
            )
        } else {
            (Vec::new(), Vec::new())
        };

        if child_node_ids != node.child_node_ids() || child_object_ids != old_child_object_ids {
            main.set_hierarchy_node_children(*node_id, child_node_ids, child_object_ids)?;
        }
    }

    for (node_id, _) in &nodes {
        if !alive.contains(node_id) {
            main.release_hierarchy_node(*node_id)?;
        }
    }

    let dropped: Vec<ObjectId> = main
        .iter_objects()
        .map(|(object_id, _)| object_id)
        .filter(|object_id| !kept.contains(object_id))
        .collect();

    for object_id in dropped {
        main.release_object(object_id)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::vox_doc::keep_objects::{ObjectId, keep_objects},
        test_utilities::{flipbook_id, node_clip, node_id, object_id},
    };
    use branded_id::U32Id;
    use voxcore::{VoxMain, VoxPalette};

    /// The object names in listing order.
    fn object_names(main: &VoxMain) -> Vec<&str> {
        main.iter_objects()
            .map(|(_, object)| object.name())
            .collect()
    }

    /// Each node's name, child node names, and child object names, in listing
    /// order.
    fn node_shapes(main: &VoxMain) -> Vec<(String, Vec<String>, Vec<String>)> {
        main.iter_hierarchy_nodes()
            .map(|(_, node)| {
                let child_nodes = node
                    .child_node_ids()
                    .iter()
                    .map(|&child_id| main.hierarchy_node(child_id).unwrap().name.clone())
                    .collect();

                let child_objects = node
                    .child_object_ids()
                    .unwrap()
                    .iter()
                    .map(|&child_id| main.object(child_id).unwrap().name().to_owned())
                    .collect();

                (node.name.clone(), child_nodes, child_objects)
            })
            .collect()
    }

    /// The root node names in order.
    fn root_names(main: &VoxMain) -> Vec<String> {
        main.root_hierarchy_node_ids()
            .iter()
            .map(|&root_id| main.hierarchy_node(root_id).unwrap().name.clone())
            .collect()
    }

    /// A `node_shapes` entry built from names.
    fn shape(
        name: &str,
        child_nodes: &[&str],
        child_objects: &[&str],
    ) -> (String, Vec<String>, Vec<String>) {
        (
            name.to_owned(),
            child_nodes.iter().map(|name| name.to_string()).collect(),
            child_objects.iter().map(|name| name.to_string()).collect(),
        )
    }

    /// Two roots. `root` places `a` and holds `group`, which places `b` and
    /// `c`. `other` places `d`. Object `e` is unplaced.
    fn scene() -> (VoxMain, Vec<ObjectId>) {
        let mut main = VoxMain::default();

        let a_id = object_id(&mut main, "a");
        let b_id = object_id(&mut main, "b");
        let c_id = object_id(&mut main, "c");
        let d_id = object_id(&mut main, "d");
        let e_id = object_id(&mut main, "e");

        let group_id = node_id(&mut main, "group", vec![], vec![b_id, c_id]);
        let root_id = node_id(&mut main, "root", vec![group_id], vec![a_id]);
        let other_id = node_id(&mut main, "other", vec![], vec![d_id]);
        main.push_root_hierarchy_node_id(root_id).unwrap();
        main.push_root_hierarchy_node_id(other_id).unwrap();

        (main, vec![a_id, b_id, c_id, d_id, e_id])
    }

    #[test]
    fn keeping_every_object_leaves_the_scene_as_it_was() {
        let (mut main, ids) = scene();

        let before = (
            node_shapes(&main),
            root_names(&main),
            object_names(&main).len(),
        );

        keep_objects(&mut main, &ids).unwrap();

        assert_eq!(
            (
                node_shapes(&main),
                root_names(&main),
                object_names(&main).len()
            ),
            before
        );
        assert_eq!(object_names(&main), ["a", "b", "c", "d", "e"]);
        main.validate().unwrap();
    }

    #[test]
    fn keeping_one_object_prunes_the_nodes_left_placing_nothing() {
        let (mut main, ids) = scene();

        keep_objects(&mut main, &[ids[2]]).unwrap();

        // Only `c` remains. `group` and `root` survive as its ancestors, their
        // other children gone. `other` is dropped with `d`.
        assert_eq!(object_names(&main), ["c"]);
        assert_eq!(
            node_shapes(&main),
            [shape("group", &[], &["c"]), shape("root", &["group"], &[])]
        );
        assert_eq!(root_names(&main), ["root"]);
        main.validate().unwrap();

        // The holes compact away for a deterministic write.
        main.gc().unwrap();
        assert_eq!(main.object_count(), 1);
        assert_eq!(main.hierarchy_node_count(), 2);
        main.validate().unwrap();
    }

    #[test]
    fn a_kept_unplaced_object_survives_without_a_node() {
        let (mut main, ids) = scene();

        keep_objects(&mut main, &[ids[4]]).unwrap();

        assert_eq!(object_names(&main), ["e"]);
        assert_eq!(main.hierarchy_node_count(), 0);
        assert!(main.root_hierarchy_node_ids().is_empty());
        main.validate().unwrap();
    }

    #[test]
    fn a_shared_node_survives_through_any_parent_and_a_dead_parent_goes() {
        let mut main = VoxMain::default();

        let a_id = object_id(&mut main, "a");
        let b_id = object_id(&mut main, "b");

        // `shared` places `a` under both `left` and `right`. `right` also
        // places `b`.
        let shared_id = node_id(&mut main, "shared", vec![], vec![a_id]);
        let left_id = node_id(&mut main, "left", vec![shared_id], vec![]);
        let right_id = node_id(&mut main, "right", vec![shared_id], vec![b_id]);
        main.push_root_hierarchy_node_id(left_id).unwrap();
        main.push_root_hierarchy_node_id(right_id).unwrap();

        keep_objects(&mut main, &[a_id]).unwrap();

        assert_eq!(object_names(&main), ["a"]);
        assert_eq!(
            node_shapes(&main),
            [
                shape("shared", &[], &["a"]),
                shape("left", &["shared"], &[]),
                shape("right", &["shared"], &[]),
            ]
        );
        assert_eq!(root_names(&main), ["left", "right"]);

        // Keeping only a re-added `b`, which no node places, drops every node.
        let mut main = main;
        let b_id = object_id(&mut main, "b");
        keep_objects(&mut main, &[b_id]).unwrap();

        assert_eq!(object_names(&main), ["b"]);
        assert_eq!(main.hierarchy_node_count(), 0);
        main.validate().unwrap();
    }

    #[test]
    fn keeping_the_object_order_and_the_palettes() {
        let (mut main, ids) = scene();
        main.retain_palette(VoxPalette::default()).unwrap();

        keep_objects(&mut main, &[ids[3], ids[0]]).unwrap();

        // Objects keep the listing order, not the order given.
        assert_eq!(object_names(&main), ["a", "d"]);
        assert_eq!(main.palette_count(), 1);
        main.validate().unwrap();
    }

    #[test]
    fn an_unknown_object_is_an_error_that_changes_nothing() {
        let (mut main, ids) = scene();

        let before = node_shapes(&main);

        assert!(keep_objects(&mut main, &[ids[0], U32Id::from_u32(99)]).is_err());

        assert_eq!(node_shapes(&main), before);
        assert_eq!(object_names(&main), ["a", "b", "c", "d", "e"]);
    }

    #[test]
    fn dropping_a_node_a_clip_drives_is_an_error_that_changes_nothing() {
        let (mut main, ids) = scene();

        let other_id = main.root_hierarchy_node_ids()[1];

        main.retain_clip(node_clip(other_id)).unwrap();

        let before = (node_shapes(&main), root_names(&main));

        let error = keep_objects(&mut main, &[ids[0]]).unwrap_err();

        assert!(error.to_string().contains("driven by clips"), "{error}");
        assert_eq!((node_shapes(&main), root_names(&main)), before);
        assert_eq!(object_names(&main), ["a", "b", "c", "d", "e"]);
    }

    /// `flame` flips between `a` and `b`, and `other` places `c`. Both are
    /// roots.
    fn flipbook_scene() -> (VoxMain, [ObjectId; 3]) {
        let mut main: VoxMain = VoxMain::default();
        let a_id = object_id(&mut main, "a");
        let b_id = object_id(&mut main, "b");
        let c_id = object_id(&mut main, "c");
        let flame_id = flipbook_id(&mut main, "flame", vec![a_id, b_id]);
        let other_id = node_id(&mut main, "other", vec![], vec![c_id]);
        main.set_root_hierarchy_node_ids(vec![flame_id, other_id])
            .unwrap();

        (main, [a_id, b_id, c_id])
    }

    #[test]
    fn a_flipbook_keeps_all_its_frames_or_none() {
        let (mut main, [a_id, b_id, _]) = flipbook_scene();
        keep_objects(&mut main, &[a_id, b_id]).unwrap();
        assert_eq!(object_names(&main), ["a", "b"]);
        assert_eq!(main.hierarchy_node_count(), 1);
        main.validate().unwrap();

        let (mut main, [_, _, c_id]) = flipbook_scene();
        keep_objects(&mut main, &[c_id]).unwrap();
        assert_eq!(object_names(&main), ["c"]);
        assert_eq!(main.hierarchy_node_count(), 1);
        main.validate().unwrap();
    }

    #[test]
    fn keeping_some_frames_is_an_error_that_changes_nothing() {
        let (mut main, [a_id, _, _]) = flipbook_scene();

        let error = keep_objects(&mut main, &[a_id]).unwrap_err();

        assert!(error.to_string().contains("is a flipbook"), "{error}");
        assert_eq!(object_names(&main), ["a", "b", "c"]);
        assert_eq!(main.hierarchy_node_count(), 2);
    }
}
