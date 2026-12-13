use crate::BVoxHierarchyNode;
use branded_id::U32Id;

/// A flipbook track's frame at a sampled time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VoxFlipbookFrame {
    /// The flipbook the track drives.
    pub node_id: U32Id<BVoxHierarchyNode>,

    /// The frame it shows, as an index into the flipbook's frames.
    pub frame: usize,
}
