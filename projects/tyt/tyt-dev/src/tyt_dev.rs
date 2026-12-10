use crate::{
    Dependencies, Result,
    commands::{CreateCommand, Hook},
};
use clap::Subcommand;
use tyt_release::TytRelease;
#[cfg(feature = "quest")]
use voxrender_bench_adb::VoxrenderBenchAdb;
#[cfg(feature = "vxl")]
use vxl::commands::VxlTrials;

/// The commands for working on the tyt repository.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum TytDev {
    #[command(name = "create-command")]
    CreateCommand(CreateCommand),

    #[command(name = "hook")]
    Hook(Hook),

    /// Times the voxrender bench's Quest app over adb with the headset off
    /// the face.
    #[cfg(feature = "quest")]
    #[command(name = "quest", subcommand)]
    Quest(VoxrenderBenchAdb),

    /// Releases the named workspace crates and only the workspace crates they
    /// need.
    #[command(name = "release", subcommand)]
    Release(TytRelease),

    /// Runs the voxel-modeling trials.
    #[cfg(feature = "vxl")]
    #[command(name = "trials", subcommand)]
    Trials(VxlTrials),
}

impl TytDev {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            TytDev::CreateCommand(cmd) => cmd.execute(dependencies),

            TytDev::Hook(cmd) => cmd.execute(dependencies),

            #[cfg(feature = "quest")]
            TytDev::Quest(quest) => {
                Ok(quest.execute(dependencies.voxrender_bench_adb_dependencies())?)
            }

            TytDev::Release(release) => {
                Ok(release.execute(dependencies.tyt_release_dependencies())?)
            }

            #[cfg(feature = "vxl")]
            TytDev::Trials(trials) => Ok(trials.execute(dependencies.vxl_trials_dependencies())?),
        }
    }
}
