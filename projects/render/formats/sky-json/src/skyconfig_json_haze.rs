#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A base's haze, strongest at the horizon.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonHaze {
    /// The color as `#RRGGBB`.
    pub color: String,

    /// The elevation in degrees over which the haze falls off.
    pub height: f64,

    /// How much the haze covers the sky at the horizon, from `0` to `1`.
    pub strength: f64,
}
