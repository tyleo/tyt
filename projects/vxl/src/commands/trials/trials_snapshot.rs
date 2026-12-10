use crate::Result;
use clap::Parser;
use vxl_trials::{dependencies::Dependencies, snapshot};

/// The slots' `PostToolUse` hook. After a Bash call that writes PNGs, it copies
/// the slot's new PNGs, SDF scripts, and reports into `_runs/<run>/passes/<n>`.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "snapshot",
    after_help = "PNGs with no voxj written since the last snapshot join that pass. The files a call \
                  writes decide, because a session can voxelize and render from a script. \
                  _runs/<run>/voxelizes lists the tool use of each call that wrote a voxj."
)]
pub struct TrialsSnapshot {}

impl TrialsSnapshot {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        Ok(snapshot(&dependencies)?)
    }
}
