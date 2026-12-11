use crate::{
    Dependencies, Result,
    commands::{
        ProfileObjectVoxelsCommand, ProfileVerb, load_mesh_profile_set, load_render_profile_set,
    },
};
use clap::Subcommand;

/// The `profile object` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileObjectCommand {
    /// Inspects the profiles `object mesh --profile` can apply.
    #[command(
        name = "mesh",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `object mesh --profile` can apply, grouped by the `.vxlconfig` \
             that supplies each. Built-in profiles group under `built in`"
        ))
    )]
    ProfileObjectMesh(ProfileVerb),

    /// Inspects the profiles `object render --profile` can apply.
    #[command(
        name = "render",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `object render --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each. Built-in profiles group under `built in`"
        ))
    )]
    ProfileObjectRender(ProfileVerb),

    /// Inspects the profiles an `object voxels` command can apply.
    #[command(name = "voxels", subcommand)]
    ProfileObjectVoxels(ProfileObjectVoxelsCommand),
}

impl ProfileObjectCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            ProfileObjectCommand::ProfileObjectMesh(verb) => {
                verb.execute(&load_mesh_profile_set(&dependencies)?, dependencies)
            }

            ProfileObjectCommand::ProfileObjectRender(verb) => {
                verb.execute(&load_render_profile_set(&dependencies)?, dependencies)
            }

            ProfileObjectCommand::ProfileObjectVoxels(voxels) => voxels.execute(dependencies),
        }
    }
}
