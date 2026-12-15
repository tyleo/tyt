use crate::{SkyJsonBackground, SkyJsonSprite};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sky. Its image paths are relative to the file holding it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonSky {
    /// What the sky draws under its sprites.
    pub background: SkyJsonBackground,

    /// How much light the sky's pixels carry into reflections. `1` when the
    /// JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "full_strength"))]
    pub strength: f64,

    /// The sprites, drawn in order over the background. Empty when the JSON
    /// omits them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub sprites: Vec<SkyJsonSprite>,
}

#[cfg(feature = "serde")]
fn full_strength() -> f64 {
    1.0
}
