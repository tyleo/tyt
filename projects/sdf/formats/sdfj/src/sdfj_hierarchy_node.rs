use crate::SdfjAxisRotation;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A part's place in the hierarchy: an entry of
/// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjHierarchyNode {
    /// The part's name.
    pub name: String,

    /// The joint the part turns about, in meters.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub pivot: [f64; 3],

    /// How far the part moves, in meters.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub offset: [f64; 3],

    /// The rotations of the part about its pivot, in order.
    pub rotation: Vec<SdfjAxisRotation>,

    /// Whether the part keeps its node when the hierarchy flattens.
    pub joint: bool,

    /// Indices into
    /// [`SdfjRuntimeState::objects`](crate::SdfjRuntimeState::objects).
    pub child_objects: Vec<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes), each
    /// before this node.
    pub child_nodes: Vec<usize>,
}
