use std::io::Result as IOResult;

/// An MP4 taking its frames in order.
pub trait Mp4Writer {
    /// Appends the frame `rgb`, 8-bit RGB rows of the video's size.
    fn write_frame(&mut self, rgb: &[u8]) -> IOResult<()>;

    /// Ends the video after its last frame. Errors when the encoder fails.
    fn finish(self) -> IOResult<()>;
}
