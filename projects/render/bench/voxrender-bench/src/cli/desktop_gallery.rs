use crate::cli::{DrawArgs, PlaceArgs, ProfileArgs, SkyArgs};
use clap::{Args, value_parser};
use std::path::PathBuf;

/// What the desktop app's gallery shows and how it draws.
#[derive(Args, Clone, Debug)]
pub struct DesktopGallery {
    /// The directory that holds the models.
    #[arg(value_name = "models-dir")]
    pub directory: PathBuf,

    /// Text from the path of the model the gallery opens with, in place of
    /// the first.
    #[arg(value_name = "text", long)]
    pub model: Option<String>,

    /// The width the window opens at, in the display's points.
    #[arg(
        value_name = "points",
        long,
        required = false,
        value_parser = value_parser!(u32).range(1..=4096)
    )]
    pub width: u32,

    /// The height the window opens at, in the display's points.
    #[arg(
        value_name = "points",
        long,
        required = false,
        value_parser = value_parser!(u32).range(1..=4096)
    )]
    pub height: u32,

    /// The seconds the window stays open. Without it, the window stays open
    /// until someone closes it.
    #[arg(value_name = "seconds", long)]
    pub seconds: Option<f64>,

    #[command(flatten)]
    pub places: PlaceArgs,

    #[command(flatten)]
    pub profiles: ProfileArgs,

    #[command(flatten)]
    pub draw: DrawArgs,

    #[command(flatten)]
    pub sky: SkyArgs,
}
