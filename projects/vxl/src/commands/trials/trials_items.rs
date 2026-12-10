use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, list_items};

/// Lists every item a round's analyses recorded, each with the id a finding's
/// evidence uses.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "items",
    after_help = "An id reads <prompt>.<run>.<field><index> for a run's item or <prompt>.<field><index> \
                  for a prompt's. The run fields are c flatColors, f failures, o operationsLacked, r \
                  reportDataLacked, s skillMisses, and w workarounds. The prompt fields are k comparison \
                  and x stressFindings."
)]
pub struct TrialsItems {
    /// The archived round to read in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,

    /// The first and last prompt numbers to list. All of them by default.
    #[arg(value_name = "prompt", num_args = 2)]
    pub range: Vec<usize>,
}

impl TrialsItems {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(list_items(
            &dependencies,
            self.round.as_deref(),
            match self.range.as_slice() {
                [first, last] => Some((*first, *last)),

                _ => None,
            },
        )?)
    }
}
