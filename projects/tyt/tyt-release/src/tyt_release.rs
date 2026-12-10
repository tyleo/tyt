use crate::{
    Dependencies, Result,
    commands::{ReleaseBump, ReleasePlan, ReleasePublish},
};
use clap::Subcommand;

/// Releases the named workspace crates and only the workspace crates they
/// need.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum TytRelease {
    #[command(name = "plan")]
    Plan(ReleasePlan),

    #[command(name = "bump")]
    Bump(ReleaseBump),

    #[command(name = "publish")]
    Publish(ReleasePublish),
}

impl TytRelease {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            TytRelease::Plan(cmd) => cmd.execute(dependencies),
            TytRelease::Bump(cmd) => cmd.execute(dependencies),
            TytRelease::Publish(cmd) => cmd.execute(dependencies),
        }
    }
}
