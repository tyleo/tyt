use crate::{
    NamedCliValue, PositiveF64,
    commands::{ImageEntry, LightEntry, NonNegativeF64, SpotCone, ViewEntry},
};
use serde::{Deserialize, Deserializer, de::Error as DeError};
use sky_json::SkyEntry;
use std::{collections::BTreeMap, num::NonZeroU32};
use ty_preferences::{Description, Profile};
use voxsmith::operations::object::RenderOcclusion;

/// A render profile. Each element mirrors an `object render` flag. An
/// unknown key errors at load.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RenderProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// Mirrors `--width`.
    pub(crate) width: Option<NonZeroU32>,

    /// Mirrors `--height`.
    pub(crate) height: Option<NonZeroU32>,

    /// Mirrors `--sky`, with its paths relative to the directory of the
    /// `.vxlconfig` holding the profile.
    pub(crate) sky: Option<SkyEntry>,

    /// Mirrors `--occlusion`.
    pub(crate) occlusion: Option<NamedCliValue<RenderOcclusion>>,

    /// Mirrors `--scene-scale`.
    pub(crate) scene_scale: Option<PositiveF64>,

    /// Mirrors `--bloom-strength`.
    pub(crate) bloom_strength: Option<NonNegativeF64>,

    /// Mirrors `--bloom-radius`.
    pub(crate) bloom_radius: Option<PositiveF64>,

    /// Mirrors `--bloom-threshold`.
    pub(crate) bloom_threshold: Option<NonNegativeF64>,

    /// Mirrors `--views-from` per entry. Only the views travel.
    pub(crate) views_from: Vec<String>,

    /// Mirrors the `--view-*` flags, keyed by name.
    pub(crate) views: BTreeMap<String, ViewEntry>,

    /// Mirrors `--images-from` per entry. Only the images travel.
    pub(crate) images_from: Vec<String>,

    /// Mirrors the `--image*` flags, keyed by the name that suffixes the file.
    pub(crate) images: BTreeMap<String, ImageEntry>,

    /// Mirrors `--lights-from` per entry. Only the rig travels.
    pub(crate) lights_from: Vec<String>,

    /// Mirrors the `--light-*` flags. A light's list position gives its
    /// index. An empty list sets a rig with no lights, and an absent one sets
    /// no rig.
    #[serde(deserialize_with = "deserialize_rig")]
    pub(crate) lights: Option<Vec<LightEntry>>,
}

impl Profile for RenderProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }
}

/// A rig whose spot lights each hold a cone, the inner angle below the outer.
fn deserialize_rig<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<LightEntry>>, D::Error> {
    let lights = Vec::<LightEntry>::deserialize(deserializer)?;

    for (index, light) in (0..).zip(&lights) {
        if let LightEntry::Spot {
            inner_cone,
            outer_cone,
            ..
        } = light
        {
            SpotCone::new(inner_cone.0, outer_cone.0)
                .map_err(|reason| D::Error::custom(format!("light {index}'s {reason}")))?;
        }
    }

    Ok(Some(lights))
}

#[cfg(test)]
mod tests {
    use crate::commands::RenderProfile;

    #[test]
    fn an_unknown_key_errors_at_every_depth() {
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "size": 1 }"#).is_err());
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "width": 0 }"#).is_err());
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "bloomRadius": 0 }"#).is_err());
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "bloomStrength": -1 }"#).is_err());
        assert!(
            serde_json::from_str::<RenderProfile>(r#"{ "views": { "a": { "fovy": 1 } } }"#)
                .is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "views": { "a": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 0, "position": [0, 0, 0] } } } }"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "views": { "a": { "transform": { "kind": "world", "position": [0, 0, 0], "rotation": { "kind": "look-at", "value": [0, 0, 0, 1] } } } } }"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "lights": [{ "kind": "hemisphere", "range": 1 }] }"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "sky": { "kind": "embedded", "value": { "background": { "kind": "color", "color": "blue" } } } }"#
            )
            .is_err()
        );
    }

    #[test]
    fn an_empty_list_errors_at_load_and_an_empty_rig_loads() {
        let error =
            serde_json::from_str::<RenderProfile>(r#"{ "views": { "a": { "select": [] } } }"#)
                .unwrap_err()
                .to_string();
        assert!(error.contains("the list is empty"), "{error}");
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "images": { "a": { "kind": "sheet", "views": [] } } }"#
            )
            .is_err()
        );

        let rig = |json: &str| serde_json::from_str::<RenderProfile>(json).unwrap().lights;
        assert_eq!(rig(r#"{ "lights": [] }"#), Some(Vec::new()));
        assert_eq!(rig("{}"), None);
    }

    #[test]
    fn a_fov_a_spot_s_cone_and_a_sheet_s_views_check_at_load() {
        let error_of = |json: &str| {
            serde_json::from_str::<RenderProfile>(json)
                .unwrap_err()
                .to_string()
        };

        let error = error_of(r#"{ "views": { "a": { "fov": 180 } } }"#);
        assert!(error.contains("less than 180"), "{error}");

        let error = error_of(
            r#"{ "lights": [{ "kind": "hemisphere" }, { "kind": "spot", "outerCone": 120 }] }"#,
        );
        assert!(
            error.contains("light 1's cone runs from 0 to 120 degrees"),
            "{error}"
        );

        // The inner angle meets the default outer angle.
        let error = error_of(r#"{ "lights": [{ "kind": "spot", "innerCone": 45 }] }"#);
        assert!(
            error.contains("light 0's cone runs from 45 to 45 degrees"),
            "{error}"
        );

        let error = error_of(
            r#"{ "images": { "sides": { "kind": "sheet", "views": ["front", "top", "front"] } } }"#,
        );
        assert!(error.contains("lists the view `front` twice"), "{error}");
    }

    #[test]
    fn a_kind_outside_the_vocabulary_errors() {
        assert!(
            serde_json::from_str::<RenderProfile>(r#"{ "lights": [{ "kind": "area" }] }"#).is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "views": { "a": { "transform": { "kind": "rig", "position": [0, 0, 0] } } } }"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "lights": [{ "kind": "directional", "transform": { "kind": "subject", "rotation": { "kind": "look-at" } } }] }"#
            )
            .is_err()
        );
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "occlusion": "traced" }"#).is_err());
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "views": { "a": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 0, "distance": "near" } } } }"#
            )
            .is_err()
        );
    }
}
