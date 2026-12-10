use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, print_errors};

/// Prints each failed tool call in a run's transcript with the command before
/// it.
#[derive(Clone, Debug, Parser)]
#[command(name = "errors")]
pub struct TrialsErrors {
    /// The archived round to read in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,

    /// The run.
    #[arg(value_name = "run")]
    pub run: String,
}

impl TrialsErrors {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(print_errors(
            &dependencies,
            self.round.as_deref(),
            &self.run,
        )?)
    }
}
