use crate::{VoxjHierarchyNode, VoxjTransform};

/// A flipbook with the given frames and an identity transform.
pub fn flipbook(rest_frame: usize, frames: Vec<usize>) -> VoxjHierarchyNode {
    VoxjHierarchyNode::Flipbook {
        name: "f".to_owned(),
        transform: VoxjTransform::default(),
        rest_frame,
        frames,
    }
}
