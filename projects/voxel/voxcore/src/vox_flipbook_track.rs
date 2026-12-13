use crate::BVoxHierarchyNode;
use branded_id::U32Id;

/// A track that picks the frame a flipbook shows. It always steps.
#[derive(Clone, Debug, PartialEq)]
pub struct VoxFlipbookTrack {
    /// The flipbook it drives.
    pub node_id: U32Id<BVoxHierarchyNode>,

    /// Key times in seconds.
    pub times: Vec<f64>,

    /// Each key's frame, as an index into the flipbook's frames.
    pub frames: Vec<usize>,
}
