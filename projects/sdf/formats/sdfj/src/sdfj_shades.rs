#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

/// One `shades` call: an entry of
/// [`SdfjRuntimeState::shades`](crate::SdfjRuntimeState::shades).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjShades {
    /// The material the shades vary.
    pub base: u32,

    /// The name of the color property the shades step. `baseColor` when the
    /// JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "base_color"))]
    pub color: String,

    /// How many shades the call returns.
    pub count: NonZeroU32,

    /// The lightness step between neighboring shades. `0.05` when the JSON
    /// omits it.
    #[cfg_attr(
        feature = "serde",
        serde(default = "shade_spread", serialize_with = "crate::finite")
    )]
    pub spread: f64,
}

#[cfg(feature = "serde")]
fn base_color() -> String {
    "baseColor".to_owned()
}

#[cfg(feature = "serde")]
fn shade_spread() -> f64 {
    0.05
}
