use crate::{BSdfHierarchyNode, BSdfObject};
use branded_id::U32Id;

/// What an [`SdfHierarchyNode`](crate::SdfHierarchyNode) places.
#[derive(Clone, Debug, PartialEq)]
pub enum SdfHierarchyNodeKind {
    /// A part that places its steps' object and its child parts.
    Node {
        /// Whether the part keeps its node when the hierarchy flattens.
        joint: bool,

        /// The part's object, when its list holds steps.
        child_object_ids: Vec<U32Id<BSdfObject>>,

        /// The nodes of the part's child parts.
        child_node_ids: Vec<U32Id<BSdfHierarchyNode>>,
    },

    /// A part that shows one of its frames at a time. No frame repeats.
    Flipbook {
        /// The frame shown at rest, as an index into `frame_ids`.
        rest_frame: usize,

        /// The objects shown as frames.
        frame_ids: Vec<U32Id<BSdfObject>>,
    },
}
