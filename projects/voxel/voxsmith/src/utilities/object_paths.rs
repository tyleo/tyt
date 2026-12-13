use crate::utilities::NodePath;
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{BVoxObject, VoxExt, VoxMain};

/// Every object's path strings, one per placement (a placing node's path plus
/// the object name), or the bare object name when no node places it. Each entry
/// pairs the object's id with a path.
pub fn object_paths<T: VoxExt>(
    main: &VoxMain<T>,
    node_paths: &[NodePath],
) -> Vec<(U32Id<BVoxObject>, String)> {
    let mut placed = HashSet::new();

    let mut paths = Vec::new();

    for NodePath { node_id, path, .. } in node_paths {
        let node = main
            .hierarchy_node(*node_id)
            .expect("a node path reaches one of the main's nodes");

        for &object_id in node.placed_object_ids() {
            let object = main
                .object(object_id)
                .expect("a node places one of the main's objects");

            placed.insert(object_id);

            paths.push((object_id, format!("{path}/{}", object.name())));
        }
    }

    for (object_id, object) in main.iter_objects() {
        if !placed.contains(&object_id) {
            paths.push((object_id, object.name().to_owned()));
        }
    }

    paths
}
