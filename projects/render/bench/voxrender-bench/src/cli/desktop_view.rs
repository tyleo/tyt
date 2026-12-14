use crate::cli::{DrawArgs, LookArgs, ProfileArgs, SkyArgs, parse_positive};
use clap::{Args, value_parser};
use std::path::PathBuf;

/// The view the desktop app draws and how it draws it.
#[derive(Args, Clone, Debug)]
pub struct DesktopView {
    /// The start of a bench scene's name, such as `S1`, or the path of a
    /// Voxel Json model.
    #[arg(value_name = "scene")]
    pub scene: String,

    /// The PNG to write.
    #[arg(value_name = "output-png")]
    pub output: PathBuf,

    /// The width of the image.
    #[arg(
        value_name = "pixels",
        long,
        default_value_t = 1680,
        value_parser = value_parser!(u32).range(1..=8192)
    )]
    pub width: u32,

    /// The height of the image.
    #[arg(
        value_name = "pixels",
        long,
        default_value_t = 1760,
        value_parser = value_parser!(u32).range(1..=8192)
    )]
    pub height: u32,

    /// The most bytes of a scene's tiles one page holds. Without it, a page
    /// holds what one storage binding does. A small page splits a small scene.
    #[arg(value_name = "bytes", long, value_parser = value_parser!(u64).range(1024..))]
    pub page_bytes: Option<u64>,

    /// The seconds into a moving bench scene's motion. Without it, the scene
    /// stands where its motion starts.
    #[arg(value_name = "seconds", long, value_parser = parse_positive)]
    pub seconds: Option<f64>,

    #[command(flatten)]
    pub look: LookArgs,

    #[command(flatten)]
    pub sky: SkyArgs,

    #[command(flatten)]
    pub profiles: ProfileArgs,

    #[command(flatten)]
    pub draw: DrawArgs,
}
