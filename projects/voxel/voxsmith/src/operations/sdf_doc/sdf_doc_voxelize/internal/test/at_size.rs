use crate::{
    operations::sdf_doc::SdfSampleOptions,
    utilities::{FlattenMode, GridResolution, VoxelFrame},
};

/// The options that sample at `voxel_size` under the world frame, unflattened,
/// with each step's writes recorded.
pub fn at_size(voxel_size: f64) -> SdfSampleOptions {
    SdfSampleOptions {
        resolution: GridResolution::VoxelSize(voxel_size),
        frame: VoxelFrame::World,
        flatten: FlattenMode::None,
        record_writes: true,
    }
}
