use crate::SkyJsonSkySprite;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sky: a background and the sprites drawn over it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonSky {
    /// The background, an index into
    /// [`SkyJsonRuntimeState::backgrounds`](crate::SkyJsonRuntimeState::backgrounds).
    pub background: usize,

    /// How much light the sky's pixels carry into reflections, zero or
    /// more.
    pub strength: f64,

    /// The sprites, drawn in order over the background.
    pub sprites: Vec<SkyJsonSkySprite>,
}
