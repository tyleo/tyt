use crate::{
    Dependencies, Result,
    commands::{
        ProfileMeshDocCommand, ProfileObjectCommand, ProfilePaletteCommand, ProfileSdfDocCommand,
    },
};
use clap::Subcommand;

/// The `profile` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileCommand {
    /// Inspects the profiles a `mesh-doc` command can apply.
    #[command(name = "mesh-doc", subcommand)]
    ProfileMeshDoc(ProfileMeshDocCommand),

    /// Inspects the profiles an `object` command can apply.
    #[command(name = "object", subcommand)]
    ProfileObject(ProfileObjectCommand),

    /// Inspects the profiles a `palette` command can apply.
    #[command(name = "palette", subcommand)]
    ProfilePalette(ProfilePaletteCommand),

    /// Inspects the profiles an `sdf-doc` command can apply.
    #[command(name = "sdf-doc", subcommand)]
    ProfileSdfDoc(ProfileSdfDocCommand),
}

impl ProfileCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            ProfileCommand::ProfileMeshDoc(mesh_doc) => mesh_doc.execute(dependencies),
            ProfileCommand::ProfileObject(object) => object.execute(dependencies),
            ProfileCommand::ProfilePalette(palette) => palette.execute(dependencies),
            ProfileCommand::ProfileSdfDoc(sdf_doc) => sdf_doc.execute(dependencies),
        }
    }
}
