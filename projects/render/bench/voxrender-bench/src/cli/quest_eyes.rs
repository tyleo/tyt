use crate::cli::{parse_part, parse_positive};
use clap::{ArgAction, Args};

/// How the Quest app draws the headset's eyes. The line's profiles give the
/// defaults.
#[derive(Args, Clone, Debug)]
pub struct QuestEyes {
    /// Whether the app draws the runtime's foveated inset: each eye at half
    /// its pixels over its whole field of view, and an inset view over its
    /// middle at the whole pixels.
    #[arg(
        value_name = "insets",
        long,
        required = false,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub insets: bool,

    /// The eyes' detail under the inset, in multiples of the inset's. Over
    /// 1 the eyes draw coarser copies than the inset.
    #[arg(value_name = "times", long, required = false, value_parser = parse_positive)]
    pub eyes_detail: f64,

    /// The part of the eyes' recommended size the app draws along each
    /// side.
    #[arg(value_name = "part", long, required = false, value_parser = parse_part)]
    pub scale: f64,
}
