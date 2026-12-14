use crate::{
    Dependencies, Result,
    commands::{SkyDocBake, SkyDocValidate},
};
use clap::Subcommand;

/// The `sky-doc` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum SkyDocCommand {
    #[command(name = "bake")]
    SkyDocBake(SkyDocBake),

    #[command(name = "validate")]
    SkyDocValidate(SkyDocValidate),
}

impl SkyDocCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            SkyDocCommand::SkyDocBake(bake) => bake.execute(dependencies),
            SkyDocCommand::SkyDocValidate(validate) => validate.execute(dependencies),
        }
    }
}
