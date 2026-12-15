use crate::{
    NamedCliValue, PositiveF64,
    commands::{ResolutionEntry, TileEdge},
};
use serde::Deserialize;
use ty_preferences::{Description, Profile};
use voxsmith::utilities::{FillMode, FlattenMode, VoxelFrame};

/// An `sdf-doc voxelize` profile, whose elements each mirror a flag. A key the
/// profile leaves out takes the flag's default.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SdfDocVoxelizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// Mirrors `--resolution` and `--voxel-size`.
    pub(crate) resolution: ResolutionEntry,

    /// Mirrors `--frame`.
    pub(crate) frame: NamedCliValue<VoxelFrame>,

    /// Mirrors `--fill-mode`.
    pub(crate) fill_mode: NamedCliValue<FillMode>,

    /// Mirrors `--flatten`.
    pub(crate) flatten: NamedCliValue<FlattenMode>,

    /// Mirrors `--report`.
    pub(crate) report: bool,

    /// Mirrors `--tile`. Absent, the run samples untiled.
    pub(crate) tile: Option<TileEdge>,
}

impl Default for SdfDocVoxelizeProfile {
    /// The flags' defaults.
    fn default() -> Self {
        SdfDocVoxelizeProfile {
            description: None,
            resolution: ResolutionEntry::VoxelSize {
                size: PositiveF64(1.0),
            },
            frame: NamedCliValue(VoxelFrame::World),
            fill_mode: NamedCliValue(FillMode::Solid),
            flatten: NamedCliValue(FlattenMode::None),
            report: false,
            tile: None,
        }
    }
}

impl Profile for SdfDocVoxelizeProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }
}
