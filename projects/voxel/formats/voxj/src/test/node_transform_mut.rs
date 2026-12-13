use crate::{VoxjHierarchyNode, VoxjTransform};

/// The transform of `node`, whatever its kind.
pub fn node_transform_mut(node: &mut VoxjHierarchyNode) -> &mut VoxjTransform {
    let (VoxjHierarchyNode::Node { transform, .. } | VoxjHierarchyNode::Flipbook { transform, .. }) =
        node;

    transform
}
