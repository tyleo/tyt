use crate::{
    Result,
    cli::{StackedProfile, required},
    settings::BudgetSettings,
};
use clap::{ArgAction, Args};
use std::num::NonZeroUsize;
use voxrender_bench_config::{NonNegativeF64, PartF64, PositiveF64};

/// How the Quest gallery's budget moves each frame's part and detail to
/// hold its time on the GPU.
#[derive(Args, Clone, Debug)]
pub struct QuestBudget {
    /// The milliseconds of GPU time the budget aims a frame at.
    #[arg(value_name = "milliseconds", long)]
    pub gpu_aim: Option<PositiveF64>,

    /// The part of the eyes' width and height under a history at the
    /// budget's best rung, at its start, and at its least rung. The budget
    /// moves the part between them.
    #[arg(
        value_names = ["best", "start", "least"],
        long,
        num_args = 3,
        action = ArgAction::Set,
        conflicts_with = "history_scale"
    )]
    pub history_budget: Option<Vec<PartF64>>,

    /// The detail at the budget's best rung, at its start, and at its least
    /// rung. The budget moves the detail between them.
    #[arg(
        value_names = ["best", "start", "least"],
        long,
        num_args = 3,
        action = ArgAction::Set,
        conflicts_with = "detail"
    )]
    pub detail_budget: Option<Vec<NonNegativeF64>>,

    /// Whether late frames cut the budget at once, ahead of the runtime's
    /// count of the GPU's time. A frame shows late where it shows two or
    /// more display periods after the one before.
    #[arg(
        value_name = "late-cut",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub late_cut: Option<bool>,

    /// The late frames that cut the budget, and the last frames the budget
    /// watches for them.
    #[arg(
        value_names = ["frames", "window"],
        long,
        num_args = 2,
        action = ArgAction::Set
    )]
    pub late_frames: Option<Vec<NonZeroUsize>>,
}

impl QuestBudget {
    /// The budget's settings. Errors on a value nothing sets.
    pub(crate) fn settings(&self, stacked: &StackedProfile) -> Result<BudgetSettings> {
        let profile = &stacked.profile;

        let late_frames: Option<[NonZeroUsize; 2]> = (self.late_frames.as_deref()).map(|late| {
            late.try_into()
                .expect("clap's num_args guarantees a whole occurrence")
        });

        Ok(BudgetSettings {
            gpu_aim: required(self.gpu_aim, profile.gpu_aim, "--gpu-aim")?.into(),
            late: if required(self.late_cut, profile.late_cut, "--late-cut")? {
                let late = required(late_frames, profile.late_frames, "--late-frames")?;

                Some(late.map(NonZeroUsize::get))
            } else {
                None
            },
        })
    }
}
