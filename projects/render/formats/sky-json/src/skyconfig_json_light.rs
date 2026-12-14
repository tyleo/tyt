#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The light that shades a sky's clouds. Azimuth `0` faces +Z and `90`
/// faces +X.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonLight {
    /// Degrees about the vertical.
    pub azimuth: f64,

    /// Degrees above the horizon.
    pub elevation: f64,

    /// The color clouds' rims catch, as `#RRGGBB`.
    pub color: String,
}
