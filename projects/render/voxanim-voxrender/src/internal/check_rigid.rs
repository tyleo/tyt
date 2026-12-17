use voxcore::VoxClipPose;

/// Errors when `pose` shows a flipbook frame or drives a material, which a
/// placement's transform cannot follow.
pub fn check_rigid(pose: &VoxClipPose) -> Result<(), String> {
    if !pose.flipbook_frames.is_empty() {
        return Err(
            "the pose shows flipbook frames, which no placement's transform follows".to_owned(),
        );
    }

    if !pose.material_values.is_empty() {
        return Err("the pose drives materials, which no placement's transform follows".to_owned());
    }

    Ok(())
}
