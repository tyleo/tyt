use crate::utilities::ResolutionReference;
use std::num::NonZeroU32;

/// How the voxel size is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridResolution {
    /// The edge length of one voxel, in the document's units.
    VoxelSize(f64),

    /// A reference side divided into `count` voxels.
    ReferenceCount {
        /// The side to divide.
        reference: ResolutionReference,

        /// Voxels along the side.
        count: NonZeroU32,
    },
}
