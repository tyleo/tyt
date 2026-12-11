use crate::CliValue;
use voxsmith::operations::mesh_doc::VoxelScale;

impl CliValue for VoxelScale {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            VoxelScale::Bake,
            "bake",
            "Apply node scale to the geometry, so every object's cubes are the voxel size",
        ),
        (
            VoxelScale::Keep,
            "keep",
            "Keep node scale on the node, so a scaled object's cubes scale with it. The voxel size \
             is in unscaled units, and world references are rejected",
        ),
    ];
}
