#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sprite: a square image laid on a sky in its own grid.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonSprite {
    /// The sprite's image, an index into
    /// [`SkyJsonRuntimeState::images`](crate::SkyJsonRuntimeState::images).
    pub image: usize,

    /// The angle across the sprite in degrees, above `0` and below `180`.
    pub width: f64,
}
