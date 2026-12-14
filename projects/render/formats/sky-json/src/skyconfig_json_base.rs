use crate::{SkyconfigJsonHaze, SkyconfigJsonPanorama, SkyconfigJsonStop};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The background a sky's layers draw over.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyconfigJsonBase {
    /// The colors by elevation, blended between neighbors in OKLab.
    pub stops: Vec<SkyconfigJsonStop>,

    /// The haze at the horizon. A panorama hides it. Clouds fade toward its
    /// color either way.
    pub haze: SkyconfigJsonHaze,

    /// An equirectangular image in place of the stops and the haze. `None`
    /// draws the stops and the haze.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub panorama: Option<SkyconfigJsonPanorama>,
}
