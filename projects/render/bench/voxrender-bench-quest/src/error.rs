use ash::{LoadingError, vk::Result as VkResult};
use jni::errors::Error as JniError;
use openxr::{EntryError, Version, sys::Result as XrResult};
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use voxrender_bench::Error as BenchError;
use voxrender_bench_config::Error as ConfigError;
use voxrender_wgpu::Error as RendererError;
use wgpu::{
    BufferAsyncError, Features, MapRangeError, PollError, RequestDeviceError,
    hal::{DeviceError, InstanceError},
};

/// Why the app stopped.
#[derive(Debug)]
pub enum Error {
    /// The OpenXR loader would not load.
    Entry(EntryError),

    /// An OpenXR call failed.
    Xr(XrResult),

    /// The runtime lacks `XR_KHR_vulkan_enable2`.
    NoVulkanEnable2,

    /// The runtime takes no Vulkan version this app creates.
    VulkanVersion {
        /// The oldest version the runtime takes.
        min: Version,

        /// The newest version the runtime takes.
        max: Version,
    },

    /// The Vulkan library would not load.
    VulkanLoad(LoadingError),

    /// A Vulkan call failed.
    Vulkan(VkResult),

    /// The physical device has no graphics queue.
    NoGraphicsQueue,

    /// wgpu would not wrap the Vulkan instance.
    HalInstance(InstanceError),

    /// wgpu would not wrap the physical device.
    NoAdapter,

    /// The adapter lacks features the app needs.
    MissingFeatures(Features),

    /// wgpu would not wrap the Vulkan device.
    HalDevice(DeviceError),

    /// wgpu would not open the device.
    Device(RequestDeviceError),

    /// The system cannot show an opaque layer.
    NoOpaqueBlend,

    /// The runtime offers no foveated inset.
    NoInsets,

    /// The stereo view configuration has other than two views.
    ViewCount(usize),

    /// The two eyes recommend different image sizes.
    UnequalViews,

    /// No swapchain format has a wgpu format this app maps.
    NoSwapchainFormat,

    /// An image size is past what OpenXR's rectangles hold.
    ImageSize(u32),

    /// A visibility mask's indices do not form triangles over its vertices.
    VisibilityMask,

    /// A performance counter changed its unit between samples, or gave
    /// the app's GPU time in a unit other than milliseconds.
    CounterUnit(&'static str),

    /// Waiting on the GPU failed.
    Poll(PollError),

    /// A readback buffer would not map.
    Map(BufferAsyncError),

    /// A mapped readback range was unavailable.
    MapRange(MapRangeError),

    /// `getprop` would not run.
    Getprop(IOError),

    /// Reading the launch's `args` extra failed.
    LaunchArgs(JniError),

    /// The launch's line did not parse. The text holds clap's report.
    Line(String),

    /// Android gave the app no external files directory.
    NoFiles,

    /// The bench config failed.
    Config(ConfigError),

    /// The view's shader would not compile for the pipeline probe.
    ProbeShader(String),

    /// A view or a load failed.
    Renderer(RendererError),

    /// The gallery or the command line failed.
    Bench(BenchError),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Entry(error) => write!(f, "the OpenXR loader failed: {error}"),
            Error::Xr(error) => write!(f, "an OpenXR call failed: {error}"),
            Error::NoVulkanEnable2 => write!(f, "the runtime lacks XR_KHR_vulkan_enable2"),
            Error::VulkanVersion { min, max } => {
                write!(f, "the runtime takes Vulkan {min} to {max}, not 1.1")
            }
            Error::VulkanLoad(error) => write!(f, "Vulkan would not load: {error}"),
            Error::Vulkan(error) => write!(f, "a Vulkan call failed: {error}"),
            Error::NoGraphicsQueue => write!(f, "the GPU has no graphics queue"),
            Error::HalInstance(error) => write!(f, "wgpu rejected the Vulkan instance: {error}"),
            Error::NoAdapter => write!(f, "wgpu rejected the physical device"),
            Error::MissingFeatures(features) => write!(f, "the adapter lacks {features:?}"),
            Error::HalDevice(error) => write!(f, "wgpu rejected the Vulkan device: {error}"),
            Error::Device(error) => write!(f, "wgpu would not open the device: {error}"),
            Error::NoOpaqueBlend => write!(f, "the system has no opaque blend mode"),
            Error::NoInsets => write!(f, "the runtime offers no foveated inset"),
            Error::ViewCount(count) => write!(f, "the view configuration has {count} views"),
            Error::UnequalViews => write!(f, "the eyes recommend different image sizes"),
            Error::NoSwapchainFormat => write!(f, "no swapchain format maps to wgpu"),
            Error::ImageSize(size) => write!(f, "an image side of {size} is too large"),
            Error::VisibilityMask => write!(f, "a visibility mask's indices are malformed"),
            Error::CounterUnit(label) => write!(
                f,
                "the {label} counter changed its unit, or gave a time in a unit other than \
                 milliseconds"
            ),
            Error::Poll(error) => write!(f, "waiting on the GPU failed: {error}"),
            Error::Map(error) => write!(f, "a readback buffer would not map: {error}"),
            Error::MapRange(error) => write!(f, "a readback range was unavailable: {error}"),
            Error::Getprop(error) => write!(f, "getprop would not run: {error}"),
            Error::LaunchArgs(error) => write!(f, "the launch's args would not read: {error}"),
            Error::Line(report) => write!(f, "{report}"),
            Error::NoFiles => write!(f, "the app has no external files directory"),
            Error::Config(error) => write!(f, "{error}"),
            Error::ProbeShader(error) => {
                write!(
                    f,
                    "the view's shader would not compile for the probe: {error}"
                )
            }

            Error::Renderer(error) => write!(f, "{error}"),
            Error::Bench(error) => write!(f, "{error}"),
        }
    }
}

impl StdError for Error {}
