use crate::{VoxjHierarchyNode, VoxjTransform};

/// A node with the given children and an identity transform.
pub fn node(child_nodes: Vec<usize>, child_objects: Vec<usize>) -> VoxjHierarchyNode {
    VoxjHierarchyNode::Node {
        name: "n".to_owned(),
        transform: VoxjTransform::default(),
        child_nodes,
        child_objects,
    }
}
