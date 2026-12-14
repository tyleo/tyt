use png::EncodingError;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use voxrender_bench::Error as BenchError;
use voxrender_wgpu::Error as RendererError;
use wgpu::{CreateSurfaceError, RequestAdapterError, RequestDeviceError};
use winit::error::{EventLoopError, OsError};

/// Why the app failed.
#[derive(Debug)]
pub enum Error {
    /// No GPU adapter was found.
    Adapter(RequestAdapterError),

    /// The adapter would not open a device.
    Device(RequestDeviceError),

    /// A view, a load, or a check failed.
    Renderer(RendererError),

    /// The gallery or the command line failed.
    Bench(BenchError),

    /// The image's file would not open.
    Write(IOError),

    /// The image would not encode.
    Png(EncodingError),

    /// The window's event loop failed.
    EventLoop(EventLoopError),

    /// The window would not open.
    Window(OsError),

    /// The window gave no surface to draw on.
    Surface(CreateSurfaceError),

    /// The adapter cannot draw to the window's surface.
    NoSurface,

    /// The window's surface gave no image to draw a frame into.
    NoFrame,

    /// `--sky` came with a model, which takes its sky from its
    /// `.vxlconfig`.
    ModelSky,
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Adapter(error) => write!(f, "no GPU adapter: {error}"),
            Error::Device(error) => write!(f, "no GPU device: {error}"),
            Error::Renderer(error) => write!(f, "{error}"),
            Error::Bench(error) => write!(f, "{error}"),
            Error::Write(error) => write!(f, "the image's file would not open: {error}"),
            Error::Png(error) => write!(f, "the image would not encode: {error}"),
            Error::EventLoop(error) => write!(f, "the window's event loop failed: {error}"),
            Error::Window(error) => write!(f, "the window would not open: {error}"),
            Error::Surface(error) => write!(f, "the window gave no surface: {error}"),
            Error::NoSurface => write!(f, "the adapter cannot draw to the window's surface"),
            Error::NoFrame => write!(f, "the window's surface gave no image to draw into"),

            Error::ModelSky => write!(
                f,
                "--sky lays a sky over a bench scene, and a model takes its sky from the \
                 `gallery` profile of its `.vxlconfig`"
            ),
        }
    }
}

impl StdError for Error {}
