use crate::cli::{DrawArgs, ProfileArgs, QuestEyes, parse_positive};
use clap::{ArgAction, Args};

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
    #[arg(value_name = "speed", long, value_parser = parse_positive)]
    pub walk: Option<f64>,

    /// Whether the app logs each pipeline's driver statistics.
    #[arg(
        value_name = "statistics",
        long,
        default_value_t = false,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub statistics: bool,

    /// Whether a moving scene's placements move. Held still, they draw as
    /// the scene's other placements do.
    #[arg(
        value_name = "motion",
        long,
        default_value_t = true,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub motion: bool,

    /// The seconds into a moving scene's motion where its placements stand.
    /// Without it, they move with the frames drawn.
    #[arg(value_name = "seconds", long, value_parser = parse_positive)]
    pub seconds: Option<f64>,

    /// Whether the movers' shadows follow them each frame.
    #[arg(
        value_name = "mover-shadows",
        long,
        default_value_t = true,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub mover_shadows: bool,

    #[command(flatten)]
    pub draw: DrawArgs,

    #[command(flatten)]
    pub eyes: QuestEyes,
}
