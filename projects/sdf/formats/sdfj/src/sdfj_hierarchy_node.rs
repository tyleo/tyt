use crate::SdfjAxisRotation;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A part's place in the hierarchy: an entry of
/// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes). `kind` holds
/// what the part places.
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
pub enum SdfjHierarchyNode {
    /// A part that places its steps' object and its child parts.
    Node {
        /// The part's name.
        name: String,

        /// The joint the part turns about, in meters. The origin when the JSON
        /// omits it.
        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        pivot: [f64; 3],

        /// How far the part moves, in meters. Zero when the JSON omits it.
        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        offset: [f64; 3],

        /// The rotations of the part about its pivot, in order. Empty when the
        /// JSON omits them.
        #[cfg_attr(feature = "serde", serde(default))]
        rotation: Vec<SdfjAxisRotation>,

        /// Whether the part keeps its node when the hierarchy flattens. False
        /// when the JSON omits it.
        #[cfg_attr(feature = "serde", serde(default))]
        joint: bool,

        /// Indices into
        /// [`SdfjRuntimeState::objects`](crate::SdfjRuntimeState::objects).
        /// Empty when the JSON omits them.
        #[cfg_attr(feature = "serde", serde(default))]
        child_objects: Vec<u32>,

        /// Indices into
        /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes), each
        /// before this node. Empty when the JSON omits them.
        #[cfg_attr(feature = "serde", serde(default))]
        child_nodes: Vec<u32>,
    },

    /// A part that shows one of its frames at a time.
    Flipbook {
        /// The part's name.
        name: String,

        /// The joint the part turns about, in meters. The origin when the JSON
        /// omits it.
        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        pivot: [f64; 3],

        /// How far the part moves, in meters. Zero when the JSON omits it.
        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        offset: [f64; 3],

        /// The rotations of the part about its pivot, in order. Empty when the
        /// JSON omits them.
        #[cfg_attr(feature = "serde", serde(default))]
        rotation: Vec<SdfjAxisRotation>,

        /// The frame shown at rest, as an index into `frames`. The first when
        /// the JSON omits it.
        #[cfg_attr(feature = "serde", serde(default))]
        rest_frame: u32,

        /// Indices into
        /// [`SdfjRuntimeState::objects`](crate::SdfjRuntimeState::objects).
        frames: Vec<u32>,
    },
}
