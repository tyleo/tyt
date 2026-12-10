use crate::Result;
use clap::Parser;
use vxl_trials::{archive_round, dependencies::Dependencies};

/// Moves the live round aside to `rounds/<round>`.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "archive",
    after_help = "The archive takes each session's full transcript, any memory it wrote, and each arm's \
                  vxl binary and skill. Each slot keeps its .claude folder for the next round. A \
                  session's memory moves because the next session in the slot would load it."
)]
pub struct TrialsArchive {
    /// The name of the round under `rounds`.
    #[arg(value_name = "round")]
    pub round: String,
}

impl TrialsArchive {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(archive_round(&dependencies, &self.round)?)
    }
}
