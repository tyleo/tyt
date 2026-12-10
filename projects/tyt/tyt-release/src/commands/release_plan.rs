use crate::{Dependencies, Result, columns, plan_release};
use clap::Parser;

/// Prints the version bumps without changing anything.
///
/// The plan walks the named crates' workspace dependencies, skipping
/// dev-dependencies, and bumps:
///
/// 1. Every named crate
/// 2. Every crate whose packaged files changed since its `crate@version` tag
/// 3. Every crate that depends on a crate taking a breaking bump
///
/// A crate without a tag is new and ships at its current version. Bumps are
/// breaking unless `--patch` lists the crate: `0.2.3` goes to `0.3.0`, or to
/// `0.2.4` as a patch.
#[derive(Clone, Debug, Parser)]
#[command(name = "plan")]
pub struct ReleasePlan {
    /// The crates to bump as patches, comma-separated.
    #[arg(value_name = "crates", long, value_delimiter = ',')]
    pub patch: Vec<String>,

    /// The crates to release.
    #[arg(value_name = "crate", required = true)]
    pub crates: Vec<String>,
}

impl ReleasePlan {
    /// Prints the plan.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let release = plan_release(&dependencies, &self.crates, &self.patch)?;
        let rows: Vec<_> = release.bumps.iter().map(|bump| bump.row()).collect();

        dependencies.write_stdout(columns(&rows).as_bytes())
    }
}
