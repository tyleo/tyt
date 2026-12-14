#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sprite placed on a sky.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonSkySprite {
    /// The sprite, an index into
    /// [`SkyJsonRuntimeState::sprites`](crate::SkyJsonRuntimeState::sprites).
    pub sprite: usize,

    /// A unit quaternion `[x, y, z, w]` in the world frame. The sprite's
    /// center lies along its +Z and the image's up along its +Y.
    pub rotation: [f64; 4],
}
