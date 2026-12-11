use crate::{Error, EyeImage, Result, XrGpu, XrSystem};
use ash::vk::{Format as VkFormat, Handle, Image};
use openxr::{
    Extent2Di, Offset2Di, Rect2Di, Session, Swapchain, SwapchainCreateFlags, SwapchainCreateInfo,
    SwapchainSubImage, SwapchainUsageFlags, ViewConfigurationType, Vulkan as XrVulkan,
};
use voxrender_bench::GatedQueue;
use wgpu::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages, TextureUses,
    TextureView, TextureViewDescriptor, TextureViewDimension,
    hal::{
        MemoryFlags, TextureDescriptor as HalTextureDescriptor, api::Vulkan, vulkan::TextureMemory,
    },
};

/// The array layers of a pair of eyes.
const PAIR_LAYERS: u32 = 2;

/// The swapchain the views draw into, one array layer per view. An image is
/// acquired and released holding the gate of the device's queue because the
/// runtime may use the queue there.
pub struct EyeSwapchain {
    handle: Swapchain<XrVulkan>,

    /// The two-layer views of each swapchain image's pairs of eyes, in the
    /// runtime's order.
    views: Vec<Vec<TextureView>>,

    /// The pairs of eyes.
    pub pairs: u32,

    queue: GatedQueue,

    /// Each eye's image size.
    pub extent: Extent2Di,

    /// The images' format.
    pub format: TextureFormat,
}

impl EyeSwapchain {
    /// Creates the swapchain of `view_type`'s views at `scale` of their
    /// recommended size along each side, in the runtime's first format that
    /// wgpu takes, and wraps its images as wgpu textures. Errors unless the
    /// views come in pairs and recommend one size.
    pub fn new(
        xr: &XrSystem,
        gpu: &XrGpu,
        session: &Session<XrVulkan>,
        view_type: ViewConfigurationType,
        scale: f64,
    ) -> Result<Self> {
        let eyes = xr
            .instance
            .enumerate_view_configuration_views(xr.system, view_type)
            .map_err(Error::Xr)?;

        let (left, rest) = eyes.split_first().ok_or(Error::ViewCount(0))?;

        if eyes.len() % 2 != 0 {
            return Err(Error::ViewCount(eyes.len()));
        }

        if rest.iter().any(|eye| eye != left) {
            return Err(Error::UnequalViews);
        }

        let layers = u32::try_from(eyes.len()).expect("a configuration has a few views");

        let scaled = |side: u32| ((f64::from(side) * scale).round() as u32).max(1);
        let width = scaled(left.recommended_image_rect_width);
        let height = scaled(left.recommended_image_rect_height);

        let extent = Extent2Di {
            width: i32::try_from(width).map_err(|_| Error::ImageSize(width))?,
            height: i32::try_from(height).map_err(|_| Error::ImageSize(height))?,
        };

        let (xr_format, format) = session
            .enumerate_swapchain_formats()
            .map_err(Error::Xr)?
            .into_iter()
            .find_map(|xr_format| to_texture_format(xr_format).map(|format| (xr_format, format)))
            .ok_or(Error::NoSwapchainFormat)?;

        let handle = session
            .create_swapchain(&SwapchainCreateInfo {
                create_flags: SwapchainCreateFlags::EMPTY,
                usage_flags: SwapchainUsageFlags::COLOR_ATTACHMENT,
                format: xr_format,
                sample_count: 1,
                width,
                height,
                face_count: 1,
                array_size: layers,
                mip_count: 1,
            })
            .map_err(Error::Xr)?;

        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: layers,
        };

        let views = handle
            .enumerate_images()
            .map_err(Error::Xr)?
            .into_iter()
            .map(|image| {
                let hal_texture = {
                    // SAFETY: the device is wgpu's wrap of a Vulkan device.
                    let hal_device = unsafe { gpu.device.as_hal::<Vulkan>() }
                        .expect("XrGpu opens its device on Vulkan");

                    // SAFETY: the runtime created `image` to this descriptor,
                    // and the no-op drop leaves the image to the runtime.
                    unsafe {
                        hal_device.texture_from_raw(
                            Image::from_raw(image),
                            &HalTextureDescriptor {
                                label: Some("eye swapchain"),
                                size,
                                mip_level_count: 1,
                                sample_count: 1,
                                dimension: TextureDimension::D2,
                                format,
                                usage: TextureUses::COLOR_TARGET,
                                memory_flags: MemoryFlags::empty(),
                                texture_binding_view_dimension: None,
                                view_formats: Vec::new(),
                            },
                            Some(Box::new(|| {})),
                            TextureMemory::External,
                        )
                    }
                };

                // SAFETY: OpenXR hands out color images in
                // `COLOR_ATTACHMENT_OPTIMAL` and takes them back in it.
                // Nothing reads what an image first holds because a frame's
                // first pass over the image clears it.
                let texture = unsafe {
                    gpu.device.create_texture_from_hal::<Vulkan>(
                        hal_texture,
                        &TextureDescriptor {
                            label: Some("eye swapchain"),
                            size,
                            mip_level_count: 1,
                            sample_count: 1,
                            dimension: TextureDimension::D2,
                            format,
                            usage: TextureUsages::RENDER_ATTACHMENT,
                            view_formats: &[],
                            texture_binding_view_dimension: None,
                        },
                        TextureUses::COLOR_TARGET,
                        true,
                    )
                };

                (0..layers)
                    .step_by(PAIR_LAYERS as usize)
                    .map(|first| {
                        texture.create_view(&TextureViewDescriptor {
                            label: Some("eye swapchain"),
                            dimension: Some(TextureViewDimension::D2Array),
                            base_array_layer: first,
                            array_layer_count: Some(PAIR_LAYERS),
                            ..TextureViewDescriptor::default()
                        })
                    })
                    .collect()
            })
            .collect();

        Ok(EyeSwapchain {
            handle,
            views,
            pairs: layers / PAIR_LAYERS,
            queue: gpu.queue.clone(),
            extent,
            format,
        })
    }

    /// Acquires the image the next frame draws into.
    pub fn acquire(&mut self) -> Result<EyeImage<'_>> {
        EyeImage::acquire(&mut self.handle, &self.queue, &self.views)
    }

    /// The whole of view `eye`'s array layer, as a projection layer's view
    /// takes it.
    pub fn sub_image(&self, eye: u32) -> SwapchainSubImage<'_, XrVulkan> {
        SwapchainSubImage::new()
            .swapchain(&self.handle)
            .image_array_index(eye)
            .image_rect(Rect2Di {
                offset: Offset2Di { x: 0, y: 0 },
                extent: self.extent,
            })
    }
}

/// The wgpu format of `xr_format` when it is one of the sRGB formats a
/// compositor expects.
fn to_texture_format(xr_format: u32) -> Option<TextureFormat> {
    let format = VkFormat::from_raw(i32::try_from(xr_format).ok()?);

    match format {
        VkFormat::R8G8B8A8_SRGB => Some(TextureFormat::Rgba8UnormSrgb),
        VkFormat::B8G8R8A8_SRGB => Some(TextureFormat::Bgra8UnormSrgb),
        _ => None,
    }
}
