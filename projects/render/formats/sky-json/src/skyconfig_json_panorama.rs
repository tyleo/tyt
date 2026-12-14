#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// An equirectangular PNG a base draws in place of its stops and haze.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonPanorama {
    /// The PNG, twice as wide as it is tall, relative to the document.
    pub path: String,

    /// The turn in degrees about the vertical.
    pub turn: f64,

    /// The elevation in degrees above which the base's stops replace the
    /// panorama to hide a pinch overhead. `90` keeps the panorama everywhere.
    pub cap: f64,
}
