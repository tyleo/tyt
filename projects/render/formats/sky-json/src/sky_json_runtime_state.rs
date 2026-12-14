use crate::{SkyJsonCube, SkyJsonImage, SkyJsonNames, SkyJsonSky, SkyJsonSprite};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The skies of a Sky Json document and the tables they draw from, each
/// entry referenced by its index in its table.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyJsonRuntimeState {
    /// The images cubes and sprites take their pixels from.
    pub images: Vec<SkyJsonImage>,

    /// The cubes skies draw.
    pub cubes: Vec<SkyJsonCube>,

    /// The sprites skies lay over their cubes.
    pub sprites: Vec<SkyJsonSprite>,

    /// The skies.
    pub skies: Vec<SkyJsonSky>,

    /// The names other files read skies and sprites by.
    pub names: SkyJsonNames,
}
