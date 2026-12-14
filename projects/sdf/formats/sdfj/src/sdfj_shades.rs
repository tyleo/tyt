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
    pub base: usize,

    /// The name of the color property the shades step.
    pub color: String,

    /// How many shades the call returns.
    pub count: NonZeroU32,

    /// The lightness step between neighboring shades.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub spread: f64,
}
