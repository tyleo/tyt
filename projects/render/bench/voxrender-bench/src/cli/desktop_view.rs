use crate::{
    Result,
    cli::{DrawArgs, LookArgs, ProfileArgs, SkyArgs, StackedProfile},
    settings::DesktopViewSettings,
};
use clap::{Args, value_parser};
use std::{num::NonZeroU32, path::PathBuf};
use voxrender_bench_config::{BenchConfig, PageBytes, PositiveF64};

/// The most pixels along a side of the image.
const MOST_PIXELS: u32 = 8192;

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

    /// The width of the image. Defaults to 1680.
    #[arg(
        value_name = "pixels",
        long,
        value_parser = value_parser!(u32).range(1..=i64::from(MOST_PIXELS))
    )]
    pub width: Option<u32>,

    /// The height of the image. Defaults to 1760.
    #[arg(
        value_name = "pixels",
        long,
        value_parser = value_parser!(u32).range(1..=i64::from(MOST_PIXELS))
    )]
    pub height: Option<u32>,

    /// The most bytes of a scene's tiles one page holds, 1024 or more.
    /// Without it, a page holds what one storage binding does. A small page
    /// splits a small scene.
    #[arg(value_name = "bytes", long)]
    pub page_bytes: Option<PageBytes>,

    /// The seconds into a moving bench scene's motion. Without it, the scene
    /// stands where its motion starts.
    #[arg(value_name = "seconds", long)]
    pub seconds: Option<PositiveF64>,

    #[command(flatten)]
    pub look: LookArgs,

    #[command(flatten)]
    pub sky: SkyArgs,

    #[command(flatten)]
    pub profiles: ProfileArgs,

    #[command(flatten)]
    pub draw: DrawArgs,
}

impl DesktopView {
    /// The view's settings under `config`'s profiles. Errors on a value
    /// nothing sets and on one that does not fit.
    pub fn settings(&self, config: &BenchConfig) -> Result<DesktopViewSettings> {
        let stacked = StackedProfile::new(config, "scene", &self.profiles.profiles)?;

        let profile = &stacked.profile;

        let side = |flag: Option<u32>, set: Option<NonZeroU32>, key, default| match (flag, set) {
            (Some(pixels), _) => Ok(pixels),

            (None, Some(pixels)) if pixels.get() <= MOST_PIXELS => Ok(pixels.get()),

            (None, Some(pixels)) => Err(stacked.misfit(
                key,
                format!("to {pixels}, past the image's {MOST_PIXELS} pixels"),
            )),

            (None, None) => Ok(default),
        };

        Ok(DesktopViewSettings {
            scene: self.scene.clone(),
            output: self.output.clone(),
            size: [
                side(self.width, profile.width, "width", 1680)?,
                side(self.height, profile.height, "height", 1760)?,
            ],
            page_bytes: (self.page_bytes.or(profile.page_bytes)).map(u64::from),
            seconds: (self.seconds.or(profile.seconds)).map_or(0.0, f64::from),
            look: self.look.look(&stacked)?,
            sky: self.sky.settings(&stacked)?,
            draw: self.draw.held_settings(&stacked)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{cli::DesktopView, settings::DesktopViewSettings};
    use clap::{Args, Command, FromArgMatches};
    use std::path::PathBuf;
    use ty_preferences::DeserializePrefs;
    use voxrender_bench_config::{BenchConfig, BenchLayerCodec};

    /// The settings `line` gives under the built-ins and a `.voxbenchconfig`
    /// of `json`, or the error it raises.
    fn settings(json: &str, line: &str) -> Result<DesktopViewSettings, String> {
        let layer = BenchLayerCodec
            .deserialize_prefs(json.as_bytes(), "")
            .unwrap()
            .unwrap();

        let config = BenchConfig::layered([(PathBuf::from("/repo/.voxbenchconfig"), layer)]);

        let matches = DesktopView::augment_args(Command::new("view"))
            .try_get_matches_from(line.split_whitespace())
            .unwrap();

        (DesktopView::from_arg_matches(&matches).unwrap())
            .settings(&config)
            .map_err(|error| error.to_string())
    }

    #[test]
    fn a_profile_s_value_that_does_not_fit_the_view_errors() {
        let json = r#"{ "profiles": {
            "aim": { "eye": [0, 1, 2] },
            "huge": { "width": 9000 }
        } }"#;

        for (line, error) in [
            (
                "view S5 out.png --profile quest-gallery",
                "the profile `quest-gallery` sets `detail` to a budget, which only the Quest \
                 gallery takes",
            ),
            (
                "view S5 out.png --profile aim",
                "the profile `aim` sets `eye` without `lookAt`",
            ),
            (
                "view S5 out.png --profile huge",
                "the profile `huge` sets `width` to 9000, past the image's 8192 pixels",
            ),
        ] {
            assert_eq!(settings(json, line).unwrap_err(), error, "{line}");
        }

        let wide = settings(json, "view S5 out.png --profile huge --width 640").unwrap();
        assert_eq!(wide.size, [640, 1760]);
    }
}
