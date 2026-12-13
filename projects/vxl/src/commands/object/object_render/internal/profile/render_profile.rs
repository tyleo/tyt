use crate::{
    NamedCliValue, PositiveF64,
    commands::{Background, ImageEntry, LightEntry, NonNegativeF64, SkyEntry, ViewEntry},
};
use serde::Deserialize;
use std::{collections::BTreeMap, num::NonZeroU32};
use ty_preferences::{Profile, ProfileDescription};
use voxsmith::operations::object::RenderOcclusion;

/// A render profile. Each element mirrors an `object render` flag. An
/// unknown key errors at load.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RenderProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<ProfileDescription>,

    /// Mirrors `--width`.
    pub(crate) width: Option<NonZeroU32>,

    /// Mirrors `--height`.
    pub(crate) height: Option<NonZeroU32>,

    /// Mirrors `--background`.
    pub(crate) background: Option<Background>,

    /// The sky over the pixels no ray hits and in the reflections. No flag
    /// mirrors it, and a profile with a sky takes no background.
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

    /// Mirrors the `--light-*` flags. A light's list position gives its index.
    pub(crate) lights: Vec<LightEntry>,
}

impl Profile for RenderProfile {
    fn description(&self) -> Option<&ProfileDescription> {
        self.description.as_ref()
    }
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
        assert!(serde_json::from_str::<RenderProfile>(r#"{ "sky": {} }"#).is_err());
        assert!(
            serde_json::from_str::<RenderProfile>(r#"{ "sky": { "image": "a.png", "face": 8 } }"#)
                .is_err()
        );
    }

    #[test]
    fn a_sky_sprite_takes_a_square_a_width_and_a_placement() {
        let sky = |sprite: &str| {
            serde_json::from_str::<RenderProfile>(&format!(
                r#"{{ "sky": {{ "image": "a.png", "strength": 0.5, "sprites": [{sprite}] }} }}"#
            ))
        };

        assert!(
            sky(r#"{ "x": 6, "y": 0, "side": 2, "width": 8, "placement": { "kind": "light", "index": 0 } }"#)
                .is_ok()
        );
        assert!(
            sky(r#"{ "x": 6, "y": 0, "side": 2, "width": 8, "placement": { "kind": "rotation", "rotation": { "kind": "angles", "azimuth": 50, "elevation": 40 } } }"#)
                .is_ok()
        );
        assert!(
            sky(r#"{ "x": 6, "y": 0, "side": 0, "width": 8, "placement": { "kind": "light", "index": 0 } }"#)
                .is_err()
        );
        assert!(
            sky(r#"{ "x": 6, "y": 0, "side": 2, "width": 0, "placement": { "kind": "light", "index": 0 } }"#)
                .is_err()
        );
        assert!(sky(r#"{ "x": 6, "y": 0, "side": 2, "width": 8 }"#).is_err());
        assert!(
            sky(r#"{ "x": 6, "y": 0, "side": 2, "width": 8, "placement": { "kind": "sun" } }"#)
                .is_err()
        );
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
