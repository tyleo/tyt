use crate::{
    Error, Result,
    cli::{DrawArgs, PlaceArgs, ProfileArgs, SkyArgs, StackedProfile},
    settings::DesktopGallerySettings,
};
use clap::{ArgAction, Args, value_parser};
use std::{num::NonZeroU32, path::PathBuf};
use voxrender_bench_config::{BenchConfig, PositiveF64};

/// The most points along a side of the window.
const MOST_POINTS: u32 = 4096;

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
        value_parser = value_parser!(u32).range(1..=i64::from(MOST_POINTS))
    )]
    pub width: Option<u32>,

    /// The height the window opens at, in the display's points.
    #[arg(
        value_name = "points",
        long,
        value_parser = value_parser!(u32).range(1..=i64::from(MOST_POINTS))
    )]
    pub height: Option<u32>,

    /// The seconds the window stays open. Without it, the window stays open
    /// until someone closes it.
    #[arg(value_name = "seconds", long)]
    pub seconds: Option<PositiveF64>,

    /// Whether each model with a clip plays its first clip. Such a model
    /// loads from its document and skips any baked file. Defaults to
    /// `false`.
    #[arg(
        value_name = "play-clips",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub play_clips: Option<bool>,

    #[command(flatten)]
    pub places: PlaceArgs,

    #[command(flatten)]
    pub profiles: ProfileArgs,

    #[command(flatten)]
    pub draw: DrawArgs,

    #[command(flatten)]
    pub sky: SkyArgs,
}

impl DesktopGallery {
    /// The gallery's settings under `config`'s profiles. Errors on a value
    /// nothing sets and on one that does not fit.
    pub fn settings(&self, config: &BenchConfig) -> Result<DesktopGallerySettings> {
        let stacked = StackedProfile::new(config, "desktop-gallery", &self.profiles.profiles)?;

        let profile = &stacked.profile;

        let side = |flag: Option<u32>, set: Option<NonZeroU32>, key, option| match (flag, set) {
            (Some(points), _) => Ok(points),

            (None, Some(points)) if points.get() <= MOST_POINTS => Ok(points.get()),

            (None, Some(points)) => Err(stacked.misfit(
                key,
                format!("to {points}, past the window's {MOST_POINTS} points"),
            )),

            (None, None) => Err(Error::Unset {
                options: vec![option],
            }),
        };

        Ok(DesktopGallerySettings {
            directory: self.directory.clone(),
            model: self.model.clone().or_else(|| profile.model.clone()),
            size: [
                side(self.width, profile.width, "width", "--width")?,
                side(self.height, profile.height, "height", "--height")?,
            ],
            seconds: (self.seconds.or(profile.seconds)).map(f64::from),
            play_clips: self.play_clips.or(profile.play_clips).unwrap_or(false),
            places: self.places.places(config, &stacked)?,
            draw: self.draw.held_settings(&stacked)?,
            sky: self.sky.settings(&stacked)?,
        })
    }
}
