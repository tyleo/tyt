use crate::{Result, cli::StackedProfile, settings::SkySettings, sky_usage};
use clap::Args;
use sky_json::{SkyColor, SkyEntry, choose_sky};
use std::{
    path::{Path, PathBuf},
    result::Result as StdResult,
};
use voxrender::{RenderReflections, RenderSky};
use voxrender_bench_config::BenchReflections;

/// The sky a view draws its scene under, or the plain backdrop without one,
/// and what the reflections read.
#[derive(Args, Clone, Debug)]
pub struct SkyArgs {
    /// The sky in the JSON a profile's `sky` takes: a sky of a file,
    /// `{"kind": "file", "path": ..., "key": ...}`, or one written in place,
    /// `{"kind": "embedded", "value": ...}`. The sky's sun follows the
    /// scene's first light.
    #[arg(
        value_name = "sky",
        long,
        value_parser = parse_sky,
        conflicts_with_all = ["sky_file", "sky_key", "sky_background"]
    )]
    pub sky: Option<SkyEntry>,

    /// The `*.sky.json` holding the sky `--sky-key` picks.
    #[arg(value_name = "sky-file", long)]
    pub sky_file: Option<PathBuf>,

    /// The key of the sky in `--sky-file`.
    #[arg(value_name = "sky-key", long)]
    pub sky_key: Option<String>,

    /// A sky of one opaque color written in place, as `#RRGGBB`.
    #[arg(
        value_name = "sky-background",
        long,
        conflicts_with_all = ["sky_file", "sky_key"]
    )]
    pub sky_background: Option<SkyColor>,

    /// What the reflections read, `hemisphere` or `sky`. `sky` errors without a
    /// sky. Defaults to the sky where there is one, else the hemisphere lights.
    #[arg(value_name = "reflections", long, value_parser = parse_reflections)]
    pub reflections: Option<RenderReflections>,
}

impl SkyArgs {
    /// The sky and the reflections the flags or else `stacked` set. Errors as
    /// [`choose_sky`] and [`SkySettings::new`] do.
    pub(crate) fn settings(&self, stacked: &StackedProfile) -> Result<SkySettings> {
        let profile = &stacked.profile;

        let reflections = (profile.reflections).map(|reflections| match reflections {
            BenchReflections::Hemisphere => RenderReflections::Hemisphere,
            BenchReflections::Sky => RenderReflections::Sky,
        });

        SkySettings::new(
            self.chosen()?.or_else(|| profile.sky.clone()),
            self.reflections.or(reflections),
        )
    }

    /// The sky the flags alone set, with its relative paths under `directory`,
    /// or `None` for the plain backdrop.
    pub fn sky(&self, directory: &Path) -> Result<Option<RenderSky>> {
        SkySettings::new(self.chosen()?, self.reflections)?.render_sky(directory)
    }

    /// The sky the flags choose. Errors as [`choose_sky`] does.
    fn chosen(&self) -> Result<Option<SkyEntry>> {
        choose_sky(
            self.sky.clone(),
            self.sky_file.clone(),
            self.sky_key.clone(),
            self.sky_background,
        )
        .map_err(sky_usage)
    }
}

/// The sky entry `text` writes as JSON, for `--sky`.
fn parse_sky(text: &str) -> StdResult<SkyEntry, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}

/// The reflections `text` names, for `--reflections`.
fn parse_reflections(text: &str) -> StdResult<RenderReflections, String> {
    match text {
        "hemisphere" => Ok(RenderReflections::Hemisphere),
        "sky" => Ok(RenderReflections::Sky),
        _ => Err(format!("`{text}` is not one of hemisphere, sky")),
    }
}
