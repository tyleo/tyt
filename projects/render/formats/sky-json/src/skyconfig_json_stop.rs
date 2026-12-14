#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A base's color at one elevation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonStop {
    /// The elevation in degrees, from `-90` straight down to `90` straight
    /// up.
    pub at: f64,

    /// The color as `#RRGGBB`.
    pub color: String,
}
