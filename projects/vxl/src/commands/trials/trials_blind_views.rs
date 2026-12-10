use crate::Result;
use clap::Parser;
use vxl_trials::{BlindViewsOptions, blind_views, dependencies::Dependencies};

/// Renders the final models of a prompt's runs under neutral labels for a
/// judge that ranks them without knowing which run made which.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "blind-views",
    after_help = "Each model a run reported renders under the review profile with the installed vxl as \
                  <label>-sheet-<n>.png, so every run shows the same views. The files land in the \
                  round's runs/<directory>/judge, and judge-order.json beside that folder maps each \
                  label to its source. For a prompt with shots, each label's SDF scripts, reports, and \
                  .voxj documents stay in judge/models/<label> for the shot agents. Prints the files by \
                  label."
)]
pub struct TrialsBlindViews {
    /// The prompt's directory.
    #[arg(value_name = "directory")]
    pub directory: String,

    /// One source per label A, B, and so on, comma-separated: 1 and 2 for the
    /// round's runs, r1 and r2 for the reference round's.
    #[arg(value_name = "order")]
    pub order: String,

    /// The archived round to judge in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,

    /// The archived round whose runs `r1` and `r2` name.
    #[arg(value_name = "round", long)]
    pub reference: Option<String>,
}

impl TrialsBlindViews {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(blind_views(
            &dependencies,
            &BlindViewsOptions {
                directory: self.directory,
                order: self.order,
                round: self.round,
                reference: self.reference,
            },
        )?)
    }
}
