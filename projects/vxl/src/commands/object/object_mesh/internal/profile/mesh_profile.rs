use crate::{
    NamedCliValue, PositiveF64,
    commands::{
        BoundNames, ComputeIndexEntry, ExtraEntry, FileEntries, MaterialEntry, PrimitiveEntry,
        TextureShapeEntry,
    },
};
use serde::Deserialize;
use std::collections::BTreeMap;
use ty_preferences::{Profile, ProfileDescription};
use voxsmith::operations::object::Method;

/// A profile, each element mirroring an `object mesh` flag. An unknown key
/// errors at load.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct MeshProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<ProfileDescription>,

    /// Mirrors `--values-from` per entry. Writers never travel.
    pub(crate) values_from: Vec<String>,

    /// Mirrors `--compute-index`, each domain key holding its bound names.
    pub(crate) compute_index: ComputeIndexEntry,

    /// Mirrors `--compute-occlusion` per bound name.
    pub(crate) compute_occlusion: BoundNames,

    /// Mirrors `--compute-voxel-position` per bound name.
    pub(crate) compute_voxel_position: BoundNames,

    /// Mirrors `--value` per entry.
    pub(crate) values: Vec<String>,

    /// Mirrors `--scene-scale`.
    pub(crate) scene_scale: Option<PositiveF64>,

    /// Mirrors `--method`.
    pub(crate) method: Option<NamedCliValue<Method>>,

    /// Mirrors `--texture-shape`.
    pub(crate) texture_shape: Option<TextureShapeEntry>,

    /// The files written beside the mesh.
    pub(crate) files: FileEntries,

    /// Mirrors `--material-count` by length. Absent, count 0.
    pub(crate) materials: Vec<MaterialEntry>,

    /// Mirrors `--primitive` per entry. Absent, the implicit primitive.
    pub(crate) primitives: Vec<PrimitiveEntry>,

    /// Mirrors the `--write-mesh-extra-*` flags, an entry per name.
    pub(crate) mesh_extras: BTreeMap<String, ExtraEntry>,
}

impl Profile for MeshProfile {
    fn description(&self) -> Option<&ProfileDescription> {
        self.description.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use crate::commands::MeshProfile;

    #[test]
    fn an_unknown_key_errors_at_every_depth() {
        assert!(serde_json::from_str::<MeshProfile>(r#"{ "value": [] }"#).is_err());
        assert!(
            serde_json::from_str::<MeshProfile>(r#"{ "computeIndex": { "edge": "e" } }"#).is_err()
        );
        assert!(serde_json::from_str::<MeshProfile>(r#"{ "files": { "gif": {} } }"#).is_err());
        assert!(serde_json::from_str::<MeshProfile>(r#"{ "materials": [{ "uv": [] }] }"#).is_err());
        assert!(
            serde_json::from_str::<MeshProfile>(
                r#"{ "materials": [{ "slots": { "a": { "kind": "value", "value": "v", "file": "f" } } }] }"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<MeshProfile>(
                r#"{ "meshExtras": { "a": { "kind": "json-file", "file": "f", "value": "v" } } }"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<MeshProfile>(r#"{ "primitives": [{ "builtin": {} }] }"#)
                .is_err()
        );
    }
}
