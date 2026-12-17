use crate::{
    Result,
    cli::{DrawArgs, ProfileArgs, QuestEyes, StackedProfile},
    settings::QuestSceneSettings,
};
use clap::{ArgAction, Args};
use voxrender_bench_config::{BenchConfig, PositiveF64};

/// Which bench scene the Quest app shows and how it draws.
#[derive(Args, Clone, Debug)]
pub struct QuestScene {
    /// The start of the bench scene's name.
    #[arg(value_name = "scene", default_value = "S1")]
    pub scene: String,

    #[command(flatten)]
    pub profiles: ProfileArgs,

    /// The meters a second the view walks 60 m out from the scene's view
    /// and back.
    #[arg(value_name = "speed", long)]
    pub walk: Option<PositiveF64>,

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

    /// Whether a moving scene's placements move. Held still, they draw as
    /// the scene's other placements do. Defaults to `true`.
    #[arg(
        value_name = "motion",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub motion: Option<bool>,

    /// The seconds into a moving scene's motion where its placements stand.
    /// Without it, they move with the frames drawn.
    #[arg(value_name = "seconds", long)]
    pub seconds: Option<PositiveF64>,

    /// Whether the movers' shadows follow them each frame. Defaults to `true`.
    #[arg(
        value_name = "mover-shadows",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub mover_shadows: Option<bool>,

    #[command(flatten)]
    pub draw: DrawArgs,

    #[command(flatten)]
    pub eyes: QuestEyes,
}

impl QuestScene {
    /// The scene's settings under `config`'s profiles. Errors on a value
    /// nothing sets and on one that does not fit.
    pub fn settings(&self, config: &BenchConfig) -> Result<QuestSceneSettings> {
        let stacked = StackedProfile::new(config, "quest-scene", &self.profiles.profiles)?;

        let profile = &stacked.profile;

        Ok(QuestSceneSettings {
            scene: self.scene.clone(),
            walk: (self.walk.or(profile.walk)).map(f64::from),
            statistics: self.statistics.or(profile.statistics).unwrap_or(false),
            motion: self.motion.or(profile.motion).unwrap_or(true),
            seconds: (self.seconds.or(profile.seconds)).map(f64::from),
            mover_shadows: self.mover_shadows.or(profile.mover_shadows).unwrap_or(true),
            draw: self.draw.held_settings(&stacked)?,
            eyes: self.eyes.settings(&stacked)?,
        })
    }
}
