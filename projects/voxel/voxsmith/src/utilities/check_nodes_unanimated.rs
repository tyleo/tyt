use crate::Result;
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{BVoxHierarchyNode, Error as VoxError, VoxExt, VoxMain};

/// Errors on the first node of `node_ids`, in listing order, that a clip
/// drives.
pub fn check_nodes_unanimated<T: VoxExt>(
    main: &VoxMain<T>,
    node_ids: &HashSet<U32Id<BVoxHierarchyNode>>,
) -> Result<()> {
    for (node_id, _) in main.iter_hierarchy_nodes() {
        if !node_ids.contains(&node_id) {
            continue;
        }

        let clip_ids = main.clip_ids_driving_hierarchy_node(node_id);

        if !clip_ids.is_empty() {
            return Err(VoxError::HierarchyNodeAnimated { node_id, clip_ids }.into());
        }
    }

    Ok(())
}
