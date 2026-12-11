use crate::{Dependencies, Result};
use clap::Subcommand;
use tyt_claude::TytClaude;
use tyt_cubemap::TytCubemap;
#[cfg(feature = "dev")]
use tyt_dev::TytDev;
use tyt_fbx::TytFbx;
use tyt_fs::TytFS;
use tyt_image::TytImage;
use tyt_material::TytMaterial;
use tyt_meshy::TytMeshy;
use tyt_oai::TytOAI;
use tyt_vmax::TytVMax;
use vxl::Vxl;

/// The main command for `tyt`, which ties all my command-line tools together.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum Tyt {
    #[command(name = "claude", subcommand)]
    Claude(TytClaude),

    #[command(name = "cubemap", subcommand)]
    Cubemap(TytCubemap),

    /// The commands for working on the tyt repository.
    #[cfg(feature = "dev")]
    #[command(name = "dev", subcommand)]
    Dev(TytDev),

    #[command(name = "fs", subcommand)]
    FS(TytFS),

    #[command(name = "fbx", subcommand)]
    Fbx(TytFbx),

    #[command(name = "image", subcommand)]
    Image(TytImage),

    #[command(name = "material", subcommand)]
    Material(TytMaterial),

    #[command(name = "meshy", subcommand)]
    Meshy(TytMeshy),

    #[command(name = "oai", subcommand)]
    OAI(TytOAI),

    #[command(name = "vmax", subcommand)]
    VMax(TytVMax),

    #[command(name = "vxl", subcommand)]
    Vxl(Vxl),
}

impl Tyt {
    /// Runs the selected sub-crate command.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        match self {
            Tyt::Claude(claude) => claude.execute(deps.tyt_claude_dependencies())?,
            Tyt::Cubemap(cubemap) => cubemap.execute(deps.tyt_cubemap_dependencies())?,
            #[cfg(feature = "dev")]
            Tyt::Dev(dev) => dev.execute(deps.tyt_dev_dependencies())?,
            Tyt::Fbx(fbx) => fbx.execute(deps.tyt_fbx_dependencies())?,
            Tyt::FS(fs) => fs.execute(deps.tyt_fs_dependencies())?,
            Tyt::Image(image) => image.execute(deps.tyt_image_dependencies())?,
            Tyt::Material(material) => material.execute(deps.tyt_material_dependencies())?,
            Tyt::Meshy(meshy) => meshy.execute(deps.tyt_meshy_dependencies())?,
            Tyt::OAI(oai) => oai.execute(deps.tyt_oai_dependencies())?,
            Tyt::VMax(vmax) => vmax.execute(deps.tyt_vmax_dependencies())?,
            Tyt::Vxl(vxl) => vxl.execute(deps.vxl_dependencies())?,
        }

        Ok(())
    }
}
