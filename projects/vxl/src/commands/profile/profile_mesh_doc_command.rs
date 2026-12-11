use crate::{
    Dependencies, Result,
    commands::{ProfileVerb, load_mesh_doc_voxelize_profile_set},
};
use clap::Subcommand;

/// The `profile mesh-doc` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileMeshDocCommand {
    /// Inspects the profiles `mesh-doc voxelize --profile` can apply.
    #[command(
        name = "voxelize",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `mesh-doc voxelize --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfileMeshDocVoxelize(ProfileVerb),
}

impl ProfileMeshDocCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            ProfileMeshDocCommand::ProfileMeshDocVoxelize(verb) => verb.execute(
                &load_mesh_doc_voxelize_profile_set(&dependencies)?,
                dependencies,
            ),
        }
    }
}
