use crate::Result;
use clap::Parser;
use std::path::PathBuf;
use vxl_trials::{build_gallery, dependencies::Dependencies};

/// Builds a round's gallery page from its renders, run records, and
/// analyses.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "gallery",
    after_help = "The page lands in gallery/index.html under the trials folder for the live round, or in \
                  rounds/<round>/gallery/index.html for an archived one. A findings folder holds \
                  findings.json and the images it references. Each finding lists its evidence by the ids \
                  `trials items` prints, and every item has to sit in some finding."
)]
pub struct TrialsGallery {
    /// The archived round to build in place of the live one.
    #[arg(value_name = "round", long)]
    pub round: Option<String>,

    /// The folder holding the round's ranked findings.
    #[arg(value_name = "dir", long)]
    pub findings: Option<PathBuf>,
}

impl TrialsGallery {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(build_gallery(
            &dependencies,
            self.round.as_deref(),
            self.findings.as_deref(),
        )?)
    }
}
