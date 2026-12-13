use crate::{NamedCliValue, PositiveF64, commands::ResolutionEntry};
use serde::Deserialize;
use ty_preferences::{Profile, ProfileDescription};
use voxsmith::utilities::{FillMode, FlattenMode, VoxelFrame};

/// An `sdf-doc voxelize` profile, whose elements each mirror a flag.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SdfDocVoxelizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<ProfileDescription>,

    /// Mirrors `--resolution`.
    pub(crate) resolution: Option<ResolutionEntry>,

    /// Mirrors `--voxel-size`.
    pub(crate) voxel_size: Option<PositiveF64>,

    /// Mirrors `--frame`.
    pub(crate) frame: Option<NamedCliValue<VoxelFrame>>,

    /// Mirrors `--fill-mode`.
    pub(crate) fill_mode: Option<NamedCliValue<FillMode>>,

    /// Mirrors `--flatten`.
    pub(crate) flatten: Option<NamedCliValue<FlattenMode>>,

    /// Mirrors `--report`.
    pub(crate) report: Option<bool>,

    /// Mirrors `--tile`.
    pub(crate) tile: Option<u32>,
}

impl Profile for SdfDocVoxelizeProfile {
    fn description(&self) -> Option<&ProfileDescription> {
        self.description.as_ref()
    }
}
