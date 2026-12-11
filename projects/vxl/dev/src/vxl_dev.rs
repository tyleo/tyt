use crate::{Dependencies, Result, commands::VxlTrials};
use clap::Subcommand;
use voxrender_bench_adb::VoxrenderBenchAdb;

/// The commands for working on vxl.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum VxlDev {
    /// Times the voxrender bench's Quest app over adb with the headset off
    /// the face.
    #[command(name = "quest", subcommand)]
    Quest(VoxrenderBenchAdb),

    /// Runs the voxel-modeling trials.
    #[command(name = "trials", subcommand)]
    Trials(VxlTrials),
}

impl VxlDev {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            VxlDev::Quest(quest) => {
                Ok(quest.execute(dependencies.voxrender_bench_adb_dependencies())?)
            }

            VxlDev::Trials(trials) => trials.execute(dependencies.vxl_trials_dependencies()),
        }
    }
}
