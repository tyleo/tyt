use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, wait_trial};

/// Waits up to nine minutes for a run to finish.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "wait",
    after_help = "Prints \"done <exit code>\" or \"running <minutes> min, <passes> passes\"."
)]
pub struct TrialsWait {
    /// The run to wait for.
    #[arg(value_name = "run")]
    pub run: String,
}

impl TrialsWait {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(wait_trial(&dependencies, &self.run)?)
    }
}
