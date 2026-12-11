use crate::{Error, Result};
use openxr::{Duration as XrDuration, Result as XrResult, Swapchain, Vulkan as XrVulkan};
use voxrender_bench::GatedQueue;
use wgpu::TextureView;

/// The swapchain image a frame draws into. An image that drops before its
/// [release](Self::release) goes back to the runtime then.
#[must_use]
pub struct EyeImage<'a> {
    handle: &'a mut Swapchain<XrVulkan>,

    queue: &'a GatedQueue,

    views: &'a [TextureView],

    released: bool,
}

impl<'a> EyeImage<'a> {
    /// Acquires the next image of `handle` and waits until a frame may draw
    /// into it.
    ///
    /// # Arguments
    ///
    /// 1. `queue`: the queue whose gate the acquire and the release hold
    /// 2. `views`: the views of each image in the runtime's order
    pub fn acquire(
        handle: &'a mut Swapchain<XrVulkan>,
        queue: &'a GatedQueue,
        views: &'a [Vec<TextureView>],
    ) -> Result<Self> {
        let image = {
            let _held = queue.hold();

            handle.acquire_image().map_err(Error::Xr)?
        };

        let image = usize::try_from(image).expect("swapchain indices fit in usize");

        handle.wait_image(XrDuration::INFINITE).map_err(Error::Xr)?;

        Ok(EyeImage {
            handle,
            queue,
            views: &views[image],
            released: false,
        })
    }

    /// The image's views, one for each pair of eyes with an array layer
    /// an eye.
    pub fn views(&self) -> &[TextureView] {
        self.views
    }

    /// Hands the image back to the runtime. A frame submits its draws into
    /// the image before.
    pub fn release(mut self) -> Result<()> {
        self.released = true;

        self.release_held().map_err(Error::Xr)
    }

    fn release_held(&mut self) -> XrResult<()> {
        let _held = self.queue.hold();

        self.handle.release_image()
    }
}

impl Drop for EyeImage<'_> {
    fn drop(&mut self) {
        if self.released {
            return;
        }

        // An image drops unreleased only when its frame fails. The caller
        // gets that failure.
        if let Err(error) = self.release_held() {
            log::error!("a failed frame did not release its image: {error}");
        }
    }
}
