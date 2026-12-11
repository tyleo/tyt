use crate::{
    Dependencies, Result,
    commands::{ProfileVerb, load_object_voxels_quantize_profile_set},
};
use clap::Subcommand;

/// The `profile object voxels` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileObjectVoxelsCommand {
    /// Inspects the profiles `object voxels quantize --profile` can apply.
    #[command(
        name = "quantize",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `object voxels quantize --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfileObjectVoxelsQuantize(ProfileVerb),
}

impl ProfileObjectVoxelsCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            ProfileObjectVoxelsCommand::ProfileObjectVoxelsQuantize(verb) => verb.execute(
                &load_object_voxels_quantize_profile_set(&dependencies)?,
                dependencies,
            ),
        }
    }
}
