use crate::{
    NamedCliValue, PositiveF64,
    commands::{BloomEntry, ImageEntry, LightEntry, OutputKind, PoseEntry, SpotCone, ViewEntry},
};
use serde::{Deserialize, Deserializer, de::Error as DeError};
use sky_json::SkyEntry;
use std::{collections::BTreeMap, num::NonZeroU32};
use ty_preferences::{Description, Profile};
use voxsmith::operations::object::{RenderOcclusion, RenderReflections};

/// A render profile. Each element mirrors an `object render` flag. An
/// unknown key errors at load.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RenderProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--to`.
    pub(crate) to: Option<NamedCliValue<OutputKind>>,

    /// Mirrors `--width`.
    pub(crate) width: Option<NonZeroU32>,

    /// Mirrors `--height`.
    pub(crate) height: Option<NonZeroU32>,

    /// Mirrors `--sky`, with its paths relative to the directory of the
    /// `.vxlconfig` holding the profile.
    pub(crate) sky: Option<SkyEntry>,

    /// Mirrors `--reflections`.
    pub(crate) reflections: Option<NamedCliValue<RenderReflections>>,

    /// Mirrors `--occlusion`.
    pub(crate) occlusion: Option<NamedCliValue<RenderOcclusion>>,

    /// Mirrors `--scene-scale`.
    pub(crate) scene_scale: Option<PositiveF64>,

    /// Mirrors the `--bloom-*` flags.
    pub(crate) bloom: Option<BloomEntry>,

    /// Mirrors `--still`, `--filmstrip`, or `--play`, by its `kind`.
    pub(crate) pose: Option<PoseEntry>,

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

    fn based_on(&self) -> &[String] {
        &self.based_on
    }

    fn imports(&self) -> Vec<(&'static str, &[String])> {
        vec![
            ("imagesFrom", &self.images_from),
            ("lightsFrom", &self.lights_from),
            ("viewsFrom", &self.views_from),
        ]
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
    use crate::{
        NamedCliValue,
        commands::{PoseEntry, ProjectionEntry, ProjectionKind, RenderProfile, StillSeconds},
    };
    use voxsmith::operations::object::RenderReflections;

    #[test]
    fn an_unknown_key_errors_at_every_depth() {
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "size": 1 }"#).is_err());
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "width": 0 }"#).is_err());
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "bloom": { "spread": 1 } }"#).is_err());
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

        let error = error_of(
            r#"{ "views": { "a": { "projection": { "kind": "perspective", "fov": 180 } } } }"#,
        );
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
    fn an_image_and_a_projection_take_a_kind_and_its_keys_alone() {
        let error_of = |json: &str| {
            serde_json::from_str::<RenderProfile>(json)
                .unwrap_err()
                .to_string()
        };

        let error = error_of(r#"{ "images": { "a": {} } }"#);
        assert!(error.contains("missing field `kind`"), "{error}");

        let error = error_of(r#"{ "images": { "a": { "kind": "sheet" } } }"#);
        assert!(error.contains("missing field `views`"), "{error}");

        let error = error_of(r#"{ "images": { "a": { "kind": "view", "views": ["a"] } } }"#);
        assert!(error.contains("unknown field `views`"), "{error}");

        let error = error_of(r#"{ "views": { "a": { "projection": "orthographic" } } }"#);
        assert!(error.contains("invalid type: string"), "{error}");

        let error = error_of(
            r#"{ "views": { "a": { "projection": { "kind": "perspective", "scale": 2 } } } }"#,
        );
        assert!(error.contains("unknown field `scale`"), "{error}");

        let error = error_of(r#"{ "views": { "a": { "fov": 35 } } }"#);
        assert!(error.contains("unknown field `fov`"), "{error}");

        let profile = serde_json::from_str::<RenderProfile>(
            r#"{ "views": { "a": { "projection": { "kind": "orthographic", "scale": "fit" } } } }"#,
        )
        .unwrap();
        assert_eq!(
            profile.views["a"].projection,
            Some(ProjectionEntry::defaults(ProjectionKind::Orthographic))
        );
    }

    #[test]
    fn a_pose_takes_its_kind_s_keys() {
        let error_of = |json: &str| {
            serde_json::from_str::<RenderProfile>(json)
                .unwrap_err()
                .to_string()
        };

        let error = error_of(r#"{ "pose": { "kind": "still", "clip": "wave", "fps": 30 } }"#);
        assert!(error.contains("unknown field `fps`"), "{error}");

        let error = error_of(r#"{ "pose": { "kind": "play", "clip": "wave" } }"#);
        assert!(error.contains("missing field `fps`"), "{error}");

        let error = error_of(r#"{ "pose": { "kind": "rest" } }"#);
        assert!(error.contains("unknown variant `rest`"), "{error}");

        let error = error_of(r#"{ "to": "gif" }"#);
        assert!(
            error.contains("`gif` is not one of terminal, png, mp4"),
            "{error}"
        );

        let profile = serde_json::from_str::<RenderProfile>(
            r#"{ "pose": { "kind": "still", "clip": "wave", "seconds": 0 } }"#,
        )
        .unwrap();
        assert_eq!(
            profile.pose,
            Some(PoseEntry::Still {
                clip: "wave".to_owned(),
                seconds: StillSeconds(0.0),
            })
        );
    }

    #[test]
    fn the_reflections_load_by_name() {
        let profile =
            serde_json::from_str::<RenderProfile>(r#"{ "reflections": "hemisphere" }"#).unwrap();
        assert_eq!(
            profile.reflections,
            Some(NamedCliValue(RenderReflections::Hemisphere))
        );

        let error = serde_json::from_str::<RenderProfile>(r#"{ "reflections": "mirror" }"#)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("`mirror` is not one of hemisphere, sky"),
            "{error}"
        );
    }

    #[test]
    fn a_bloom_checks_its_values_at_load() {
        let error_of = |json: &str| {
            serde_json::from_str::<RenderProfile>(json)
                .unwrap_err()
                .to_string()
        };

        let error = error_of(r#"{ "bloom": { "radius": 0 } }"#);
        assert!(error.contains("`0` must be greater than 0"), "{error}");

        let error = error_of(r#"{ "bloom": { "strength": -1 } }"#);
        assert!(error.contains("`-1` must be 0 or more"), "{error}");
    }

    #[test]
    fn a_kind_outside_the_vocabulary_errors() {
        assert!(
            serde_json::from_str::<RenderProfile>(r#"{ "lights": [{ "kind": "area" }] }"#).is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(r#"{ "images": { "a": { "kind": "strip" } } }"#)
                .is_err()
        );
        assert!(
            serde_json::from_str::<RenderProfile>(
                r#"{ "views": { "a": { "projection": { "kind": "fisheye" } } } }"#
            )
            .is_err()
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
