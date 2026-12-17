use crate::{NamedCliValue, NoneOr, Rgba, commands::ResolutionEntry};
use serde::Deserialize;
use ty_preferences::{Description, Profile};
use voxsmith::{
    operations::mesh_doc::{MaterialMode, OutOfRangeProperty, SurfaceMode, VoxelScale},
    utilities::{FillMode, FlattenMode, VoxelFrame},
};

/// A `mesh-doc voxelize` profile, each element mirroring a flag. A key the
/// profile and its bases leave out takes the flag's default.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct MeshDocVoxelizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--resolution` and `--voxel-size`.
    pub(crate) resolution: Option<ResolutionEntry>,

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
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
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
