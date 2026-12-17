use crate::{
    NamedCliValue,
    commands::{ResolutionEntry, TileEdge},
};
use serde::Deserialize;
use ty_preferences::{Description, Profile};
use voxsmith::utilities::{FillMode, FlattenMode, VoxelFrame};

/// An `sdf-doc voxelize` profile, whose elements each mirror a flag. A key the
/// profile and its bases leave out takes the flag's default.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SdfDocVoxelizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--resolution` and `--voxel-size`.
    pub(crate) resolution: Option<ResolutionEntry>,

    /// Mirrors `--frame`.
    pub(crate) frame: Option<NamedCliValue<VoxelFrame>>,

    /// Mirrors `--fill-mode`.
    pub(crate) fill_mode: Option<NamedCliValue<FillMode>>,

    /// Mirrors `--flatten`.
    pub(crate) flatten: Option<NamedCliValue<FlattenMode>>,

    /// Mirrors `--report`.
    pub(crate) report: Option<bool>,

    /// Mirrors `--tile`. Absent, the run samples untiled.
    pub(crate) tile: Option<TileEdge>,
}

impl Profile for SdfDocVoxelizeProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
    }
}
