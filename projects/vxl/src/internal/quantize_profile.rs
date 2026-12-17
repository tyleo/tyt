use crate::{NamedCliValue, PartitionEntry};
use serde::Deserialize;
use std::num::NonZeroUsize;
use ty_preferences::{Description, Profile, ProfileMerge};
use voxsmith::utilities::{AlphaMode, ColorSpace, Dither, PropertyInterpretation, ReductionMethod};

/// A quantize profile, each element mirroring a flag `palette quantize` and
/// `object voxels quantize` share. A key the profile and its bases leave out
/// takes the flag's default.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct QuantizeProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--max-materials`.
    pub(crate) max_materials: Option<NonZeroUsize>,

    /// Mirrors `--property`.
    pub(crate) property: Option<String>,

    /// Mirrors `--interpret-property`.
    pub(crate) interpret_property: Option<NamedCliValue<PropertyInterpretation>>,

    /// Mirrors `--alpha`.
    pub(crate) alpha: Option<NamedCliValue<AlphaMode>>,

    /// Mirrors `--partition` per entry.
    pub(crate) partition: Option<PartitionEntry>,

    /// Mirrors `--method`.
    pub(crate) method: Option<NamedCliValue<ReductionMethod>>,

    /// Mirrors `--space`.
    pub(crate) space: Option<NamedCliValue<ColorSpace>>,

    /// Mirrors `--dither`.
    pub(crate) dither: Option<NamedCliValue<Dither>>,
}

impl QuantizeProfile {
    /// Copies each setting of the landed profile `name` whose claim in
    /// `merge` stands.
    pub(crate) fn overlay(
        &mut self,
        name: &str,
        profile: &Self,
        merge: &mut ProfileMerge<'_, Self>,
    ) {
        merge.overlay(
            None,
            name,
            "maxMaterials",
            &profile.max_materials,
            &mut self.max_materials,
        );
        merge.overlay(
            None,
            name,
            "property",
            &profile.property,
            &mut self.property,
        );
        merge.overlay(
            None,
            name,
            "interpretProperty",
            &profile.interpret_property,
            &mut self.interpret_property,
        );
        merge.overlay(None, name, "alpha", &profile.alpha, &mut self.alpha);
        merge.overlay(
            None,
            name,
            "partition",
            &profile.partition,
            &mut self.partition,
        );
        merge.overlay(None, name, "method", &profile.method, &mut self.method);
        merge.overlay(None, name, "space", &profile.space, &mut self.space);
        merge.overlay(None, name, "dither", &profile.dither, &mut self.dither);
    }
}

impl Profile for QuantizeProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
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
