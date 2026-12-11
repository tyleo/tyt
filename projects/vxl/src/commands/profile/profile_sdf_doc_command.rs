use crate::{
    Dependencies, Result,
    commands::{ProfileVerb, load_sdf_doc_build_profile_set, load_sdf_doc_voxelize_profile_set},
};
use clap::Subcommand;

/// The `profile sdf-doc` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileSdfDocCommand {
    /// Inspects the profiles `sdf-doc build --profile` can apply.
    #[command(
        name = "build",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `sdf-doc build --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfileSdfDocBuild(ProfileVerb),

    /// Inspects the profiles `sdf-doc voxelize --profile` can apply.
    #[command(
        name = "voxelize",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `sdf-doc voxelize --profile` can apply, grouped by the \
             `.vxlconfig` that supplies each"
        ))
    )]
    ProfileSdfDocVoxelize(ProfileVerb),
}

impl ProfileSdfDocCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            ProfileSdfDocCommand::ProfileSdfDocBuild(verb) => verb.execute(
                &load_sdf_doc_build_profile_set(&dependencies)?,
                dependencies,
            ),

            ProfileSdfDocCommand::ProfileSdfDocVoxelize(verb) => verb.execute(
                &load_sdf_doc_voxelize_profile_set(&dependencies)?,
                dependencies,
            ),
        }
    }
}
