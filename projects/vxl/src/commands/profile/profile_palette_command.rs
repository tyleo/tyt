use crate::{
    Dependencies, Result,
    commands::{
        ProfileVerb, load_palette_edit_profile_set, load_palette_quantize_profile_set,
        load_palette_show_profile_set,
    },
};
use clap::Subcommand;

/// The `profile palette` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfilePaletteCommand {
    /// Inspects the profiles `palette edit --profile` can apply.
    #[command(
        name = "edit",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `palette edit --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfilePaletteEdit(ProfileVerb),

    /// Inspects the profiles `palette quantize --profile` can apply.
    #[command(
        name = "quantize",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `palette quantize --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfilePaletteQuantize(ProfileVerb),

    /// Inspects the profiles `palette show --profile` can apply.
    #[command(
        name = "show",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `palette show --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfilePaletteShow(ProfileVerb),
}

impl ProfilePaletteCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            ProfilePaletteCommand::ProfilePaletteEdit(verb) => {
                verb.execute(&load_palette_edit_profile_set(&dependencies)?, dependencies)
            }

            ProfilePaletteCommand::ProfilePaletteQuantize(verb) => verb.execute(
                &load_palette_quantize_profile_set(&dependencies)?,
                dependencies,
            ),

            ProfilePaletteCommand::ProfilePaletteShow(verb) => {
                verb.execute(&load_palette_show_profile_set(&dependencies)?, dependencies)
            }
        }
    }
}
