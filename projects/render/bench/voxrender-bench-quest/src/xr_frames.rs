use crate::{Result, XrFrame};
use openxr::{FrameStream, Time, Vulkan as XrVulkan};
use voxrender_bench::GatedQueue;

/// A session's frames. A frame begins and ends holding the gate of the
/// device's queue because the runtime may use the queue there.
pub struct XrFrames {
    stream: FrameStream<XrVulkan>,

    queue: GatedQueue,
}

impl XrFrames {
    /// The frames of `stream`, whose session uses `queue`.
    pub fn new(stream: FrameStream<XrVulkan>, queue: GatedQueue) -> Self {
        XrFrames { stream, queue }
    }

    /// Begins the frame the runtime shows at `shown_at`.
    pub fn begin(&mut self, shown_at: Time) -> Result<XrFrame<'_>> {
        XrFrame::begin(&mut self.stream, &self.queue, shown_at)
    }
}
