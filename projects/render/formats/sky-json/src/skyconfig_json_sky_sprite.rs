#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "serde")]
use std::ops::Not;

/// A sprite a sky places, centered on a direction with its up toward the
/// zenith. Azimuth `0` faces +Z and `90` faces +X.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonSkySprite {
    /// The index of the sprite in
    /// [`SkyconfigJsonRuntimeState::sprites`](crate::SkyconfigJsonRuntimeState::sprites).
    pub sprite: usize,

    /// Degrees about the vertical.
    pub azimuth: f64,

    /// Degrees above the horizon.
    pub elevation: f64,

    /// Whether the sprite is the sky's sun, which a renderer places where
    /// the scene's sun shines from. A sky holds at most one.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Not::not"))]
    pub sun: bool,
}
