use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, process_metrics};

/// Measures each run's cost, time, and errors from its transcript and files
/// and compares two arms prompt by prompt.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "metrics",
    after_help = "Each spec puts one slot of a round, 1 or 2, in arm A or B. `live` names the live \
                  round. A round with its -2 slots on a second arm reads `r:1=A r:2=B`, and a slot- \
                  swapped pair adds `s:1=B s:2=A`. Each prompt scores the mean of arm B's runs minus arm \
                  A's for every metric. The scores take a sign-flip permutation test and a bootstrap \
                  interval."
)]
pub struct TrialsMetrics {
    /// The specs, each `<round>:<slot>=<arm>`.
    #[arg(value_name = "spec", required = true)]
    pub specs: Vec<String>,

    /// Prints every run's metrics first.
    #[arg(value_name = "runs", long)]
    pub runs: bool,
}

impl TrialsMetrics {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(process_metrics(&dependencies, &self.specs, self.runs)?)
    }
}
