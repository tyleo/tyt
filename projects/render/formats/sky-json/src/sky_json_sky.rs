use crate::SkyJsonSkySprite;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sky: a cube and the sprites drawn over it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonSky {
    /// The cube, an index into
    /// [`SkyJsonRuntimeState::cubes`](crate::SkyJsonRuntimeState::cubes).
    pub cube: usize,

    /// How much light the cube's pixels carry into reflections, zero or
    /// more.
    pub strength: f64,

    /// The sprites, drawn in order over the cube.
    pub sprites: Vec<SkyJsonSkySprite>,
}
