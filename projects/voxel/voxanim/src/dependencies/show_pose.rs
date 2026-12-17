use voxcore::VoxClipPose;

/// Shows a pose of a document's clip.
pub trait ShowPose {
    /// Shows `pose`, or returns why it cannot.
    fn show_pose(&mut self, pose: &VoxClipPose) -> Result<(), String>;
}
