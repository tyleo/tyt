use branded_id::U32Id;
use voxcore::{BVoxHierarchyNode, BVoxObject, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain};

/// Adds a hierarchy node named `name` placing the given child nodes and
/// objects, and returns its id.
pub fn node_id(
    main: &mut VoxMain,
    name: &str,
    child_node_ids: Vec<U32Id<BVoxHierarchyNode>>,
    child_object_ids: Vec<U32Id<BVoxObject>>,
) -> U32Id<BVoxHierarchyNode> {
    let node = VoxHierarchyNode {
        name: name.to_owned(),
        kind: VoxHierarchyNodeKind::Node {
            child_node_ids,
            child_object_ids,
        },
        ..Default::default()
    };

    main.retain_hierarchy_node(node).unwrap()
}
