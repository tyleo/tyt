use crate::Result;
use clap::Parser;
use vxl_trials::{build_viewer, dependencies::Dependencies};

/// Builds a page for ranking a judged round's models by eye, one large image
/// at a time.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "viewer",
    after_help = "Each prompt's judge folder, which `trials blind-views` and the shot agents fill, \
                  becomes one image strip per label holding the sheet's five views and the shots. A view \
                  a model lacks shows as a blank tile. The page lands in viewer/ under the trials folder \
                  for the live round, or under rounds/<round> for an archived one. It saves the places \
                  to its artifact's db."
)]
pub struct TrialsViewer {
    /// The archived round to build in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,
}

impl TrialsViewer {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(build_viewer(&dependencies, self.round.as_deref())?)
    }
}
