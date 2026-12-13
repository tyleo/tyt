use crate::{VoxjHierarchyNode, VoxjTransform};

/// A flipbook with the given frames and an identity transform.
pub fn flipbook(rest_frame: usize, frames: Vec<usize>) -> VoxjHierarchyNode {
    VoxjHierarchyNode::Flipbook {
        name: "f".to_owned(),
        transform: VoxjTransform {
            position: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0],
        },
        rest_frame,
        frames,
    }
}
