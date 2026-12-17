use crate::{
    Result,
    cli::{DrawArgs, PlaceArgs, ProfileArgs, QuestBudget, QuestEyes, SkyArgs, StackedProfile},
    settings::QuestGallerySettings,
};
use clap::{ArgAction, Args};
use voxrender_bench_config::{BenchConfig, PositiveF64};

/// What the Quest app's gallery shows and how it draws.
#[derive(Args, Clone, Debug)]
pub struct QuestGallery {
    #[command(flatten)]
    pub profiles: ProfileArgs,

    /// Text from the path of the model the gallery opens with. Without it,
    /// the gallery opens with the valley where its directory holds it.
    #[arg(value_name = "text", long)]
    pub model: Option<String>,

    /// Whether the gallery shows the models under `tests` in the app's
    /// files, in place of those under `models`. Defaults to `false`.
    #[arg(
        value_name = "tests",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub tests: Option<bool>,

    /// The seconds the gallery shows each model before it steps to the
    /// next.
    #[arg(value_name = "seconds", long)]
    pub tour: Option<PositiveF64>,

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

    /// Whether the app logs each pipeline's driver statistics. Defaults to
    /// `false`.
    #[arg(
        value_name = "statistics",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub statistics: Option<bool>,

    #[command(flatten)]
    pub places: PlaceArgs,

    #[command(flatten)]
    pub draw: DrawArgs,

    #[command(flatten)]
    pub sky: SkyArgs,

    #[command(flatten)]
    pub eyes: QuestEyes,

    #[command(flatten)]
    pub budget: QuestBudget,
}

impl QuestGallery {
    /// The gallery's settings under `config`'s profiles. Errors on a value
    /// nothing sets and on one that does not fit.
    pub fn settings(&self, config: &BenchConfig) -> Result<QuestGallerySettings> {
        let stacked = StackedProfile::new(config, "quest-gallery", &self.profiles.profiles)?;

        let profile = &stacked.profile;

        Ok(QuestGallerySettings {
            model: self.model.clone().or_else(|| profile.model.clone()),
            tests: self.tests.or(profile.tests).unwrap_or(false),
            play_clips: self.play_clips.or(profile.play_clips).unwrap_or(false),
            tour: (self.tour.or(profile.tour)).map(f64::from),
            statistics: self.statistics.or(profile.statistics).unwrap_or(false),
            places: self.places.places(config, &stacked)?,
            draw: self.draw.budget_settings(&self.budget, &stacked)?,
            sky: self.sky.settings(&stacked)?,
            eyes: self.eyes.settings(&stacked)?,
            budget: self.budget.settings(&stacked)?,
        })
    }
}
