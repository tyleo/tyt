use crate::{SkyJsonBackground, SkyJsonImage, SkyJsonNames, SkyJsonSky, SkyJsonSprite};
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
    /// The images backgrounds and sprites take their pixels from.
    pub images: Vec<SkyJsonImage>,

    /// The backgrounds skies draw.
    pub backgrounds: Vec<SkyJsonBackground>,

    /// The sprites skies lay over their backgrounds.
    pub sprites: Vec<SkyJsonSprite>,

    /// The skies.
    pub skies: Vec<SkyJsonSky>,

    /// The names other files read skies and sprites by.
    pub names: SkyJsonNames,
}
