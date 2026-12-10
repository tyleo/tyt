use crate::Result;
use clap::Parser;
use vxl_trials::{JudgeStatsOptions, dependencies::Dependencies, judge_stats};

/// Unblinds a round's judge rankings and compares two arms prompt by prompt.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "judge-stats",
    after_help = "Sources are comma-separated names such as \"run 1\" or \"reference 2\". Arm B defaults to \
                  the -2 slots, run 2 and reference 2, and arm A to the other sources. Each prompt \
                  scores the mean rank of arm A minus that of arm B over every judging, so a positive \
                  score favors arm B. The prompts' scores take a sign-flip permutation test and a \
                  bootstrap interval. Stability counts the source pairs whose order held across every \
                  judging of a prompt."
)]
pub struct TrialsJudgeStats {
    /// The archived round to read in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,

    /// Arm A's sources.
    #[arg(value_name = "sources", long = "arm-a")]
    pub arm_a: Option<String>,

    /// Arm B's sources.
    #[arg(value_name = "sources", long = "arm-b")]
    pub arm_b: Option<String>,
}

impl TrialsJudgeStats {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(judge_stats(
            &dependencies,
            &JudgeStatsOptions {
                round: self.round,
                arm_a: self.arm_a,
                arm_b: self.arm_b,
            },
        )?)
    }
}
