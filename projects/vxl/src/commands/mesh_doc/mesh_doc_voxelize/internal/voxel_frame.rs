use crate::CliValue;
use voxsmith::utilities::VoxelFrame;

impl CliValue for VoxelFrame {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            VoxelFrame::World,
            "world",
            "Build each object's grid in world space with its node transforms applied, so every \
             object's voxels align on one lattice",
        ),
        (
            VoxelFrame::Local,
            "local",
            "Build each object's grid in its own frame and keep the node's rotation and \
             translation, so a repeated object voxelizes once",
        ),
    ];
}
