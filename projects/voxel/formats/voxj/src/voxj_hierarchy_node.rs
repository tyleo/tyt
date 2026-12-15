use crate::VoxjTransform;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A node in the scene hierarchy. Nodes form a DAG.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum VoxjHierarchyNode {
    /// A node that places child nodes and child objects.
    Node {
        /// Display name of the node.
        name: String,

        /// Transform applied to this node and everything beneath it.
        #[cfg_attr(feature = "serde", serde(default))]
        transform: VoxjTransform,

        /// Indices into
        /// [`VoxjRuntimeState::nodes`](crate::VoxjRuntimeState::nodes).
        #[cfg_attr(feature = "serde", serde(default))]
        child_nodes: Vec<usize>,

        /// Indices into
        /// [`VoxjRuntimeState::objects`](crate::VoxjRuntimeState::objects).
        #[cfg_attr(feature = "serde", serde(default))]
        child_objects: Vec<usize>,
    },

    /// A node that shows one of its frames at a time.
    Flipbook {
        /// Display name of the node.
        name: String,

        /// Transform applied to the frame shown.
        #[cfg_attr(feature = "serde", serde(default))]
        transform: VoxjTransform,

        /// The frame shown at rest, as an index into `frames`.
        #[cfg_attr(feature = "serde", serde(default))]
        rest_frame: usize,

        /// Indices into
        /// [`VoxjRuntimeState::objects`](crate::VoxjRuntimeState::objects).
        frames: Vec<usize>,
    },
}
