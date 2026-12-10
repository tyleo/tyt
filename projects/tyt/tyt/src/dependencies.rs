use tyt_claude::Dependencies as TytClaudeDependencies;
use tyt_cubemap::Dependencies as TytCubemapDependencies;
#[cfg(feature = "dev")]
use tyt_dev::Dependencies as TytDevDependencies;
use tyt_fbx::Dependencies as TytFbxDependencies;
use tyt_fs::Dependencies as TytFSDependencies;
use tyt_image::Dependencies as TytImageDependencies;
use tyt_material::Dependencies as TytMaterialDependencies;
use tyt_meshy::Dependencies as TytMeshyDependencies;
use tyt_oai::Dependencies as TytOAIDependencies;
use tyt_vmax::Dependencies as TytVMaxDependencies;
use vxl::Dependencies as VxlDependencies;

/// Supplies each sub-crate's dependencies to the `tyt` commands.
pub trait Dependencies {
    type TytClaudeDependencies: TytClaudeDependencies;

    type TytCubemapDependencies: TytCubemapDependencies;

    #[cfg(feature = "dev")]
    type TytDevDependencies: TytDevDependencies;

    type TytFSDependencies: TytFSDependencies;

    type TytFbxDependencies: TytFbxDependencies;

    type TytImageDependencies: TytImageDependencies;

    type TytMaterialDependencies: TytMaterialDependencies;

    type TytMeshyDependencies: TytMeshyDependencies;

    type TytOAIDependencies: TytOAIDependencies;

    type TytVMaxDependencies: TytVMaxDependencies;

    type VxlDependencies: VxlDependencies;

    fn tyt_claude_dependencies(&self) -> Self::TytClaudeDependencies;

    fn tyt_cubemap_dependencies(&self) -> Self::TytCubemapDependencies;

    #[cfg(feature = "dev")]
    fn tyt_dev_dependencies(&self) -> Self::TytDevDependencies;

    fn tyt_fbx_dependencies(&self) -> Self::TytFbxDependencies;

    fn tyt_fs_dependencies(&self) -> Self::TytFSDependencies;

    fn tyt_image_dependencies(&self) -> Self::TytImageDependencies;

    fn tyt_material_dependencies(&self) -> Self::TytMaterialDependencies;

    fn tyt_meshy_dependencies(&self) -> Self::TytMeshyDependencies;

    fn tyt_oai_dependencies(&self) -> Self::TytOAIDependencies;

    fn tyt_vmax_dependencies(&self) -> Self::TytVMaxDependencies;

    fn vxl_dependencies(&self) -> Self::VxlDependencies;
}
