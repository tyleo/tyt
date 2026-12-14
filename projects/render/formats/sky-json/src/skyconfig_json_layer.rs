#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A layer a sky draws over its base: an entry of
/// [`SkyconfigJsonRuntimeState::layers`](crate::SkyconfigJsonRuntimeState::layers).
/// `kind` selects what paints it. Angles are in degrees and colors are
/// `#RRGGBB`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SkyconfigJsonLayer {
    /// A sheet of cloud over the whole sky, in a few flat tones shaded
    /// toward the light.
    Sheet {
        /// How much of the sky the sheet covers, from `0` to `1`.
        cover: f64,

        /// How soft the sheet's edges are.
        softness: f64,

        /// How far the sheet's shapes swirl.
        billow: f64,

        /// The octaves of noise, from `1` to `5`.
        detail: u32,

        /// The scale of the sheet's shapes.
        size: f64,

        /// How many flat tones run from `shadow` to `lit`, `2` or more.
        tones: u32,

        /// How many passes round off ragged edges.
        smoothing: u32,

        /// The color toward the light.
        lit: String,

        /// The color away from it.
        shadow: String,

        /// How much the sheet's thick parts darken, from `0` to `1`.
        dark: f64,

        /// The elevation above which the sheet stands clear of the haze.
        haze: f64,

        /// The noise's seed.
        seed: u32,
    },

    /// Clouds floating over the horizon, more of them low and each smaller
    /// the farther it lies.
    Cumulus {
        /// How many clouds.
        count: u32,

        /// The lowest elevation a cloud's base sits at.
        lowest: f64,

        /// The highest.
        highest: f64,

        /// The scale of the clouds.
        size: f64,

        /// How many flat tones run from `shadow` to `lit`, `2` or more.
        tones: u32,

        /// How many passes round off ragged edges.
        smoothing: u32,

        /// The color toward the light.
        lit: String,

        /// The color away from it.
        shadow: String,

        /// How much the clouds' bases darken, from `0` to `1`.
        dark: f64,

        /// The elevation above which the clouds stand clear of the haze.
        haze: f64,

        /// The placement's seed.
        seed: u32,
    },

    /// Single-pixel stars above an elevation.
    Stars {
        /// The share of pixels holding a star, from `0` to `1`.
        share: f64,

        /// The lowest elevation a star sits at.
        lowest: f64,

        /// The stars' two colors, the first for two in five.
        colors: [String; 2],

        /// The placement's seed.
        seed: u32,
    },
}
