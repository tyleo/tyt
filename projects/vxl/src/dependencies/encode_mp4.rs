use crate::Mp4Writer;
use std::{io::Result as IOResult, num::NonZeroU32, path::Path};

/// Encodes MP4 videos.
pub trait EncodeMp4 {
    /// A video taking its frames.
    type Mp4Writer: Mp4Writer;

    /// Starts the H.264 MP4 at `path`, `width` by `height` pixels at `fps`
    /// frames per second, replacing any file there. Errors with
    /// [`NotFound`](std::io::ErrorKind::NotFound) when the encoder is missing.
    fn start_mp4(
        &self,
        path: &Path,
        width: u32,
        height: u32,
        fps: NonZeroU32,
    ) -> IOResult<Self::Mp4Writer>;
}
