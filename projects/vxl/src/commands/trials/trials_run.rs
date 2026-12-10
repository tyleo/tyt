use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, run_trial};

/// Runs one trial headless in its slot and records the run in `_runs/<run>`.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "run",
    after_help = "The model and effort come from the run's arm in _runs/round.json. The run puts its \
                  arm's vxl first on PATH and stops after two hours."
)]
pub struct TrialsRun {
    /// The run: a prompt's directory, with `-2` for its second slot.
    #[arg(value_name = "run")]
    pub run: String,
}

impl TrialsRun {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(run_trial(&dependencies, &self.run)?)
    }
}
