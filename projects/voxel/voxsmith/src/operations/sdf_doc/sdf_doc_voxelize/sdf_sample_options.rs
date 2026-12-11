use crate::utilities::{FlattenMode, GridResolution, VoxelFrame};

/// The options [`sample`](crate::operations::sdf_doc::sample()) samples under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdfSampleOptions {
    /// How the voxel size is chosen.
    pub resolution: GridResolution,

    /// The frame each part's grid is built in. Under
    /// [`VoxelFrame::World`] each place of a part samples on its own, and
    /// under [`VoxelFrame::Local`] each part samples once for all its places.
    pub frame: VoxelFrame,

    /// How much of the part hierarchy the document flattens. Flattening
    /// samples each place at its pose on the lattice of the nearest root part
    /// or joint above it, and needs [`VoxelFrame::World`].
    pub flatten: FlattenMode,

    /// Whether each step records the cells it wrote and the steps it wrote
    /// over, which the [`report`](crate::operations::sdf_doc::report()) reads.
    pub record_writes: bool,
}
