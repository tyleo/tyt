#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "serde")]
use std::ops::Not;
use std::path::PathBuf;

/// A sprite a [`SkyJsonSky`](crate::SkyJsonSky) draws over its background.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonSprite {
    /// The sprite's square PNG.
    pub image: PathBuf,

    /// The angle across the sprite in degrees, above `0` and below `180`.
    pub width: f64,

    /// The sprite's rotation as a unit quaternion `[x, y, z, w]`. The sprite
    /// sits along its +Z, with its image's up along its +Y.
    pub rotation: [f64; 4],

    /// Whether the sprite is the sky's sun, which follows the scene's sun in
    /// place of its rotation. A sky has at most one. `false` when the JSON
    /// omits it.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Not::not"))]
    pub sun: bool,
}
