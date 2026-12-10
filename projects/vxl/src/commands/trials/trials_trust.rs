use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, trust_slots};

/// Marks every run's slot trusted in `~/.claude.json`.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "trust",
    after_help = "A headless session ignores the settings of an untrusted directory. A person runs this, \
                  never an agent, because it edits ~/.claude.json."
)]
pub struct TrialsTrust {}

impl TrialsTrust {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(trust_slots(&dependencies)?)
    }
}
