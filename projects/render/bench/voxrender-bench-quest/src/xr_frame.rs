use crate::{Error, Result};
use openxr::{
    CompositionLayerBase, EnvironmentBlendMode, FrameStream, Result as XrResult, Time,
    Vulkan as XrVulkan,
};
use voxrender_bench::GatedQueue;

/// A begun frame. A frame that drops before it [ends](Self::end) ends with
/// no layer.
#[must_use]
pub struct XrFrame<'a> {
    stream: &'a mut FrameStream<XrVulkan>,

    queue: &'a GatedQueue,

    shown_at: Time,

    ended: bool,
}

impl<'a> XrFrame<'a> {
    /// Begins the frame of `stream` that the runtime shows at `shown_at`.
    ///
    /// # Arguments
    ///
    /// 1. `queue`: the queue whose gate the begin and the frame's end hold
    pub fn begin(
        stream: &'a mut FrameStream<XrVulkan>,
        queue: &'a GatedQueue,
        shown_at: Time,
    ) -> Result<Self> {
        {
            let _held = queue.hold();

            stream.begin().map_err(Error::Xr)?;
        }

        Ok(XrFrame {
            stream,
            queue,
            shown_at,
            ended: false,
        })
    }

    /// Ends the frame with `layers`.
    pub fn end(mut self, layers: &[&CompositionLayerBase<'_, XrVulkan>]) -> Result<()> {
        self.ended = true;

        self.end_held(layers).map_err(Error::Xr)
    }

    fn end_held(&mut self, layers: &[&CompositionLayerBase<'_, XrVulkan>]) -> XrResult<()> {
        let _held = self.queue.hold();

        self.stream
            .end(self.shown_at, EnvironmentBlendMode::OPAQUE, layers)
    }
}

impl Drop for XrFrame<'_> {
    fn drop(&mut self) {
        if self.ended {
            return;
        }

        // A frame drops unended only when its work fails. The caller gets
        // that failure.
        if let Err(error) = self.end_held(&[]) {
            log::error!("a failed frame did not end: {error}");
        }
    }
}
