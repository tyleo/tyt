use crate::{
    Dependencies, Result,
    commands::{
        AnimationCommand, MeshDocCommand, NodeCommand, ObjectCommand, PaletteCommand,
        ProfileCommand, SdfDocCommand, SkyDocCommand, VoxDocCommand,
    },
};
use clap::Subcommand;
#[cfg(feature = "dev")]
use vxl_dev::VxlDev;

/// Works with voxels.
// The command line parses once, so the variants' sizes never matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum Vxl {
    /// The commands for working on vxl.
    #[cfg(feature = "dev")]
    #[command(name = "dev", subcommand)]
    Dev(VxlDev),

    /// Lists, shows, and removes animation clips.
    #[command(name = "animation", subcommand)]
    Animation(AnimationCommand),

    /// Works with whole mesh documents.
    #[command(name = "mesh-doc", subcommand)]
    MeshDoc(MeshDocCommand),

    /// Lists nodes or edits them into Voxel Json.
    #[command(name = "node", subcommand)]
    Node(NodeCommand),

    /// Edits objects into Voxel Json, meshes them into glTF, or renders them to
    /// the terminal or to PNG.
    #[command(name = "object", subcommand)]
    Object(ObjectCommand),

    /// Lists, shows, edits, and quantizes palettes.
    #[command(name = "palette", subcommand)]
    Palette(PaletteCommand),

    /// Inspects the profiles a command can apply.
    #[command(name = "profile", subcommand)]
    Profile(ProfileCommand),

    /// Works with whole SDF Json documents.
    #[command(name = "sdf-doc", subcommand)]
    SdfDoc(SdfDocCommand),

    /// Bakes sky recipes and checks sky documents.
    #[command(name = "sky-doc", subcommand)]
    SkyDoc(SkyDocCommand),

    /// Reports on, checks, and converts whole voxel documents.
    #[command(name = "vox-doc", subcommand)]
    VoxDoc(VoxDocCommand),
}

impl Vxl {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            #[cfg(feature = "dev")]
            Vxl::Dev(dev) => Ok(dev.execute(dependencies.vxl_dev_dependencies())?),
            Vxl::Animation(animation) => animation.execute(dependencies),
            Vxl::MeshDoc(mesh_doc) => mesh_doc.execute(dependencies),
            Vxl::Node(node) => node.execute(dependencies),
            Vxl::Object(object) => object.execute(dependencies),
            Vxl::Palette(palette) => palette.execute(dependencies),
            Vxl::Profile(profile) => profile.execute(dependencies),
            Vxl::SdfDoc(sdf_doc) => sdf_doc.execute(dependencies),
            Vxl::SkyDoc(sky_doc) => sky_doc.execute(dependencies),
            Vxl::VoxDoc(vox_doc) => vox_doc.execute(dependencies),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Vxl;
    use clap::{Command, Subcommand};

    #[test]
    fn every_command_passes_claps_debug_asserts() {
        Vxl::augment_subcommands(Command::new("vxl")).debug_assert();
    }
}
