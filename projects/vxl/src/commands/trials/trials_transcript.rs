use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, print_transcript};

/// Prints a run's transcript as plain text, with images and long tool output
/// cut down.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "transcript",
    after_help = "For an archived round, it reads the run's copy of the transcript. For a live run, it \
                  reads the transcript in Claude Code's project folder for the run's slot."
)]
pub struct TrialsTranscript {
    /// The archived round to read in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,

    /// The run.
    #[arg(value_name = "run")]
    pub run: String,

    /// The characters a long text keeps.
    #[arg(value_name = "limit", default_value_t = 4000)]
    pub limit: usize,
}

impl TrialsTranscript {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(print_transcript(
            &dependencies,
            self.round.as_deref(),
            &self.run,
            self.limit,
        )?)
    }
}
