use crate::{BSdfHierarchyNode, SdfInterpolation, SdfRigidTrackValues};
use branded_id::U32Id;

/// A track that drives one field of a part's placement.
#[derive(Clone, Debug, PartialEq)]
pub struct SdfRigidTrack {
    /// The node it drives: a root part's, a flipbook's, or a joint's.
    pub node_id: U32Id<BSdfHierarchyNode>,

    /// How it moves between keys.
    pub interpolation: SdfInterpolation,

    /// Key times in seconds.
    pub times: Vec<f64>,

    /// The field it drives, with the keys' values.
    pub values: SdfRigidTrackValues,
}
