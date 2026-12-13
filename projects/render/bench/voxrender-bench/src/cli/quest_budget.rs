use crate::{
    Error, Result,
    cli::{parse_detail, parse_part, parse_positive},
};
use clap::{ArgAction, Args};
use std::result::Result as StdResult;

/// How the Quest gallery's budget moves each frame's part and detail to
/// hold its time on the GPU. The line's profiles give the defaults.
#[derive(Args, Clone, Debug)]
pub struct QuestBudget {
    /// The milliseconds of GPU time the budget aims a frame at.
    #[arg(value_name = "milliseconds", long, required = false, value_parser = parse_positive)]
    pub gpu_aim: f64,

    /// The part of the eyes' width and height under a history at the
    /// budget's best rung, at its start, and at its least rung. The budget
    /// moves the part between them.
    #[arg(
        value_names = ["best", "start", "least"],
        long,
        num_args = 3,
        action = ArgAction::Set,
        value_parser = parse_part,
        conflicts_with = "history_scale"
    )]
    pub history_budget: Option<Vec<f64>>,

    /// The detail at the budget's best rung, at its start, and at its least
    /// rung. The budget moves the detail between them.
    #[arg(
        value_names = ["best", "start", "least"],
        long,
        num_args = 3,
        action = ArgAction::Set,
        value_parser = parse_detail,
        conflicts_with = "detail"
    )]
    pub detail_budget: Option<Vec<f64>>,

    /// Whether late frames cut the budget at once, ahead of the runtime's
    /// count of the GPU's time. A frame shows late where it shows two or
    /// more display periods after the one before.
    #[arg(
        value_name = "late-cut",
        long,
        required = false,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub late_cut: bool,

    /// The late frames that cut the budget, and the last frames the budget
    /// watches for them.
    #[arg(
        value_names = ["frames", "window"],
        long,
        num_args = 2,
        action = ArgAction::Set,
        value_parser = frames
    )]
    pub late_frames: Option<Vec<usize>>,
}

impl QuestBudget {
    /// The late frames that cut the budget and the frames it watches, while
    /// late frames cut it. Errors if they cut it and the line and its
    /// profiles set no `--late-frames`.
    pub fn late(&self) -> Result<Option<[usize; 2]>> {
        if !self.late_cut {
            return Ok(None);
        }

        let late = (self.late_frames.as_deref()).ok_or(Error::Unset {
            options: vec!["--late-frames"],
        })?;

        Ok(Some(
            late.try_into()
                .expect("clap's num_args guarantees a whole occurrence"),
        ))
    }
}

/// The count of frames over 0 that `text` holds.
fn frames(text: &str) -> StdResult<usize, String> {
    text.parse()
        .ok()
        .filter(|&frames: &usize| frames > 0)
        .ok_or_else(|| format!("{text:?} is not a whole number over 0"))
}
