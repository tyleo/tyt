use crate::{BVoxHierarchyNode, VoxInterpolation, VoxRigidTrackValues};
use branded_id::U32Id;

/// A track that drives one part of a node's transform.
#[derive(Clone, Debug, PartialEq)]
pub struct VoxRigidTrack {
    /// The node it drives.
    pub node_id: U32Id<BVoxHierarchyNode>,

    /// How it moves between keys.
    pub interpolation: VoxInterpolation,

    /// Key times in seconds.
    pub times: Vec<f64>,

    /// The part of the transform it drives, with the keys' values.
    pub values: VoxRigidTrackValues,
}
