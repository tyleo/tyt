/// The kind of Meshy task a task file tracks, selecting the API that serves it.
#[derive(Clone, Copy, Debug)]
pub enum TaskKind {
    /// An image-to-3D task, created by `mesh`.
    ImageTo3d,

    /// A retexture task, created by `texture`.
    Retexture,
}

impl TaskKind {
    /// Returns the task file's `taskKind` string.
    pub fn as_str(self) -> &'static str {
        match self {
            TaskKind::ImageTo3d => "image-to-3d",
            TaskKind::Retexture => "retexture",
        }
    }
}
