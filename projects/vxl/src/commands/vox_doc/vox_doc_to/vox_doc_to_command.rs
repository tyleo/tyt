use crate::{
    Dependencies, Result,
    commands::{VoxDocToPlain, VoxDocToVmax, VoxDocToVoxj},
};
use clap::Subcommand;
use voxconv::WriteFormat;

/// The `vox-doc to` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum VoxDocToCommand {
    /// Converts a voxel file to the Goxel format.
    #[command(name = "goxl", mut_arg("output", |arg| arg.help(output_help("gox"))))]
    VoxDocToGoxl(VoxDocToPlain),

    /// Converts a voxel file to the MagicaVoxel format.
    #[command(name = "mvox", mut_arg("output", |arg| arg.help(output_help("vox"))))]
    VoxDocToMvox(VoxDocToPlain),

    /// Converts a voxel file to the Qubicle Construction Library format.
    #[command(name = "qbcl", mut_arg("output", |arg| arg.help(output_help("qbcl"))))]
    VoxDocToQbcl(VoxDocToPlain),

    #[command(name = "vmax")]
    VoxDocToVmax(VoxDocToVmax),

    #[command(name = "voxj")]
    VoxDocToVoxj(VoxDocToVoxj),
}

impl VoxDocToCommand {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            VoxDocToCommand::VoxDocToGoxl(goxl) => goxl.execute(dependencies, WriteFormat::Goxl),
            VoxDocToCommand::VoxDocToMvox(mvox) => mvox.execute(dependencies, WriteFormat::MVox),
            VoxDocToCommand::VoxDocToQbcl(qbcl) => qbcl.execute(dependencies, WriteFormat::Qbcl),
            VoxDocToCommand::VoxDocToVmax(vmax) => vmax.execute(dependencies),
            VoxDocToCommand::VoxDocToVoxj(voxj) => voxj.execute(dependencies),
        }
    }
}

/// The `[output]` help of a subcommand that writes `.{extension}` files, worded
/// as clap renders an argument's doc comment.
fn output_help(extension: &str) -> String {
    format!(
        "The output `.{extension}` file to write. Defaults to the input path with a \
         `.{extension}` extension"
    )
}
