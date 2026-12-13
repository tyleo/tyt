use branded_id::U32Id;
use voxcore::{BVoxHierarchyNode, BVoxObject, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain};

/// Adds a flipbook named `name` showing `frame_ids`, resting on the first, and
/// returns its id.
pub fn flipbook_id(
    main: &mut VoxMain,
    name: &str,
    frame_ids: Vec<U32Id<BVoxObject>>,
) -> U32Id<BVoxHierarchyNode> {
    let node = VoxHierarchyNode {
        name: name.to_owned(),
        kind: VoxHierarchyNodeKind::Flipbook {
            rest_frame: 0,
            frame_ids,
        },
        ..Default::default()
    };

    main.retain_hierarchy_node(node).unwrap()
}
