use crate::{NamedCliValue, PartitionEntry};
use serde::Deserialize;
use std::num::NonZeroUsize;
use ty_preferences::{Description, Profile};
use voxcore::material::BASE_COLOR;
use voxsmith::utilities::{
    AlphaMode, ColorSpace, Dither, PartitionProperties, PropertyInterpretation, ReductionMethod,
};

/// A quantize profile, each element mirroring a flag `palette quantize` and
/// `object voxels quantize` share. A key the profile leaves out takes the
/// flag's default.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct QuantizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// Mirrors `--max-materials`.
    pub(crate) max_materials: Option<NonZeroUsize>,

    /// Mirrors `--property`.
    pub(crate) property: String,

    /// Mirrors `--interpret-property`.
    pub(crate) interpret_property: NamedCliValue<PropertyInterpretation>,

    /// Mirrors `--alpha`.
    pub(crate) alpha: Option<NamedCliValue<AlphaMode>>,

    /// Mirrors `--partition` per entry.
    pub(crate) partition: PartitionEntry,

    /// Mirrors `--method`.
    pub(crate) method: NamedCliValue<ReductionMethod>,

    /// Mirrors `--space`.
    pub(crate) space: Option<NamedCliValue<ColorSpace>>,

    /// Mirrors `--dither`.
    pub(crate) dither: NamedCliValue<Dither>,
}

impl Default for QuantizeProfile {
    /// The flags' defaults, with no `maxMaterials`.
    fn default() -> Self {
        QuantizeProfile {
            description: None,
            max_materials: None,
            property: BASE_COLOR.to_owned(),
            interpret_property: NamedCliValue(PropertyInterpretation::Auto),
            alpha: None,
            partition: PartitionEntry(PartitionProperties::Named(Vec::new())),
            method: NamedCliValue(ReductionMethod::MedianCut),
            space: None,
            dither: NamedCliValue(Dither::None),
        }
    }
}

impl Profile for QuantizeProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use crate::QuantizeProfile;

    #[test]
    fn a_bad_key_or_value_errors() {
        for json in [
            r#"{ "maxMaterials": 0 }"#,
            r#"{ "method": "voronoi" }"#,
            r#"{ "partition": ["*", "metallic"] }"#,
            r#"{ "index": 1 }"#,
            r#"{ "keepUnusedValues": true }"#,
        ] {
            assert!(
                serde_json::from_str::<QuantizeProfile>(json).is_err(),
                "{json}"
            );
        }
    }
}
