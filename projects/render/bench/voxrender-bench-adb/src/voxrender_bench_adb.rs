use crate::{
    Dependencies, Result,
    commands::{QuestStarts, QuestTime},
};
use clap::Subcommand;

/// Times the voxrender bench's Quest app over adb with the headset off the
/// face.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum VoxrenderBenchAdb {
    #[command(name = "starts")]
    Starts(QuestStarts),

    #[command(name = "time")]
    Time(QuestTime),
}

impl VoxrenderBenchAdb {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            VoxrenderBenchAdb::Starts(cmd) => cmd.execute(dependencies),
            VoxrenderBenchAdb::Time(cmd) => cmd.execute(dependencies),
        }
    }
}
