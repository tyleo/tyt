use crate::{
    Dependencies, Result,
    commands::{AnimationList, AnimationRemove, AnimationShow},
};
use clap::Subcommand;

/// The `animation` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum AnimationCommand {
    #[command(name = "list")]
    AnimationList(AnimationList),

    #[command(name = "remove")]
    AnimationRemove(AnimationRemove),

    #[command(name = "show")]
    AnimationShow(AnimationShow),
}

impl AnimationCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            AnimationCommand::AnimationList(list) => list.execute(dependencies),
            AnimationCommand::AnimationRemove(remove) => remove.execute(dependencies),
            AnimationCommand::AnimationShow(show) => show.execute(dependencies),
        }
    }
}
