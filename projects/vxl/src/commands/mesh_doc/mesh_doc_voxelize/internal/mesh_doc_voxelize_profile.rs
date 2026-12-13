use crate::{NamedCliValue, NoneOr, PositiveF64, Rgba, commands::ResolutionEntry};
use serde::Deserialize;
use ty_preferences::{Profile, ProfileDescription};
use voxsmith::{
    operations::mesh_doc::{MaterialMode, OutOfRangeProperty, SurfaceMode, VoxelScale},
    utilities::{FillMode, FlattenMode, VoxelFrame},
};

/// A `mesh-doc voxelize` profile, each element mirroring a flag.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct MeshDocVoxelizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<ProfileDescription>,

    /// Mirrors `--resolution`.
    pub(crate) resolution: Option<ResolutionEntry>,

    /// Mirrors `--voxel-size`.
    pub(crate) voxel_size: Option<PositiveF64>,

    /// Mirrors `--frame`.
    pub(crate) frame: Option<NamedCliValue<VoxelFrame>>,

    /// Mirrors `--scale`.
    pub(crate) scale: Option<NamedCliValue<VoxelScale>>,

    /// Mirrors `--flatten`.
    pub(crate) flatten: Option<NamedCliValue<FlattenMode>>,

    /// Mirrors `--fill-mode`.
    pub(crate) fill_mode: Option<NamedCliValue<FillMode>>,

    /// Mirrors `--surface-mode`.
    pub(crate) surface_mode: Option<NamedCliValue<SurfaceMode>>,

    /// Mirrors `--material-mode`.
    pub(crate) material_mode: Option<NamedCliValue<MaterialMode>>,

    /// Mirrors `--fill-color`.
    pub(crate) fill_color: Option<NoneOr<Rgba>>,

    /// Mirrors `--out-of-range-property`.
    pub(crate) out_of_range_property: Option<NamedCliValue<OutOfRangeProperty>>,
}

impl Profile for MeshDocVoxelizeProfile {
    fn description(&self) -> Option<&ProfileDescription> {
        self.description.as_ref()
    }
}
