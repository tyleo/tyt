use crate::{NamedCliValue, NoneOr, PositiveF64, Rgba, commands::ResolutionEntry};
use serde::Deserialize;
use ty_preferences::{Description, Profile};
use voxsmith::{
    operations::mesh_doc::{MaterialMode, OutOfRangeProperty, SurfaceMode, VoxelScale},
    utilities::{FillMode, FlattenMode, VoxelFrame},
};

/// A `mesh-doc voxelize` profile, each element mirroring a flag. A key the
/// profile leaves out takes the flag's default.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct MeshDocVoxelizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// Mirrors `--resolution` and `--voxel-size`.
    pub(crate) resolution: ResolutionEntry,

    /// Mirrors `--frame`.
    pub(crate) frame: NamedCliValue<VoxelFrame>,

    /// Mirrors `--scale`.
    pub(crate) scale: NamedCliValue<VoxelScale>,

    /// Mirrors `--flatten`.
    pub(crate) flatten: NamedCliValue<FlattenMode>,

    /// Mirrors `--fill-mode`.
    pub(crate) fill_mode: NamedCliValue<FillMode>,

    /// Mirrors `--surface-mode`.
    pub(crate) surface_mode: NamedCliValue<SurfaceMode>,

    /// Mirrors `--material-mode`.
    pub(crate) material_mode: NamedCliValue<MaterialMode>,

    /// Mirrors `--fill-color`.
    pub(crate) fill_color: NoneOr<Rgba>,

    /// Mirrors `--out-of-range-property`.
    pub(crate) out_of_range_property: NamedCliValue<OutOfRangeProperty>,
}

impl Default for MeshDocVoxelizeProfile {
    /// The flags' defaults.
    fn default() -> Self {
        MeshDocVoxelizeProfile {
            description: None,
            resolution: ResolutionEntry::VoxelSize {
                size: PositiveF64(1.0),
            },
            frame: NamedCliValue(VoxelFrame::World),
            scale: NamedCliValue(VoxelScale::Bake),
            flatten: NamedCliValue(FlattenMode::None),
            fill_mode: NamedCliValue(FillMode::Solid),
            surface_mode: NamedCliValue(SurfaceMode::CenterInside),
            material_mode: NamedCliValue(MaterialMode::Auto),
            fill_color: NoneOr::None,
            out_of_range_property: NamedCliValue(OutOfRangeProperty::Error),
        }
    }
}

impl Profile for MeshDocVoxelizeProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use crate::commands::MeshDocVoxelizeProfile;

    #[test]
    fn a_bad_key_errors_at_load() {
        for (json, message) in [
            (
                r#"{ "resolution": { "kind": "voxel-size", "size": 0.5, "count": 8 } }"#,
                "unknown field `count`",
            ),
            (r#"{ "fillColour": "none" }"#, "unknown field `fillColour`"),
        ] {
            let error = serde_json::from_str::<MeshDocVoxelizeProfile>(json)
                .unwrap_err()
                .to_string();
            assert!(error.contains(message), "{error}");
        }
    }
}
