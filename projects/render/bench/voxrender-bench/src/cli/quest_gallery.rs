use crate::{
    Error, Result,
    cli::{
        BudgetKnob, DrawArgs, PlaceArgs, ProfileArgs, QuestBudget, QuestEyes, SkyArgs,
        parse_positive,
    },
};
use clap::{ArgAction, Args};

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
    /// files, in place of those under `models`.
    #[arg(
        value_name = "tests",
        long,
        default_value_t = false,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub tests: bool,

    /// The seconds the gallery shows each model before it steps to the
    /// next.
    #[arg(value_name = "seconds", long, value_parser = parse_positive)]
    pub tour: Option<f64>,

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
    /// The detail the line holds or hands to the budget. Errors if the line
    /// and its profiles set neither.
    pub fn detail(&self) -> Result<BudgetKnob> {
        knob(
            self.draw.detail,
            self.budget.detail_budget.as_deref(),
            ["--detail", "--detail-budget"],
        )
    }

    /// The part the line holds or hands to the budget, where the views keep
    /// a history. Errors if they keep one and the line and its profiles set
    /// neither.
    pub fn history(&self) -> Result<Option<BudgetKnob>> {
        if !self.draw.history {
            return Ok(None);
        }

        knob(
            self.draw.history_scale,
            self.budget.history_budget.as_deref(),
            ["--history-scale", "--history-budget"],
        )
        .map(Some)
    }
}

/// The knob a `held` value or a budget's `rungs` give. Errors if neither of
/// `options` set one.
fn knob(
    held: Option<f64>,
    rungs: Option<&[f64]>,
    options: [&'static str; 2],
) -> Result<BudgetKnob> {
    match (held, rungs) {
        (Some(held), None) => Ok(BudgetKnob::Held(held)),

        (None, Some(rungs)) => Ok(BudgetKnob::Moved(
            rungs
                .try_into()
                .expect("clap's num_args guarantees a whole occurrence"),
        )),

        (None, None) => Err(Error::Unset {
            options: options.to_vec(),
        }),

        (Some(_), Some(_)) => unreachable!("a line keeps one of options that exclude each other"),
    }
}
