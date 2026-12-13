use crate::{BVoxHierarchyNode, BVoxObject};
use branded_id::U32Id;

/// What a [`VoxHierarchyNode`](crate::VoxHierarchyNode) holds beneath its
/// transform.
#[derive(Clone, Debug, PartialEq)]
pub enum VoxHierarchyNodeKind {
    /// A node that places child nodes and child objects. Within one node each
    /// direct child node and child object appears at most once.
    Node {
        /// Child nodes.
        child_node_ids: Vec<U32Id<BVoxHierarchyNode>>,

        /// Objects placed by this node.
        child_object_ids: Vec<U32Id<BVoxObject>>,
    },

    /// A node that shows one of its frames at a time. No frame repeats.
    Flipbook {
        /// The frame shown at rest, as an index into `frame_ids`.
        rest_frame: usize,

        /// The objects shown as frames.
        frame_ids: Vec<U32Id<BVoxObject>>,
    },
}

impl Default for VoxHierarchyNodeKind {
    fn default() -> Self {
        VoxHierarchyNodeKind::Node {
            child_node_ids: Vec::new(),
            child_object_ids: Vec::new(),
        }
    }
}
