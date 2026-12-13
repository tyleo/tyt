use crate::{BVoxHierarchyNode, VoxTransformField};
use branded_id::U32Id;

/// A rigid track's value at a sampled time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxNodeField {
    /// The node the track drives.
    pub node_id: U32Id<BVoxHierarchyNode>,

    /// The transform field it drives, with its value.
    pub field: VoxTransformField,
}
