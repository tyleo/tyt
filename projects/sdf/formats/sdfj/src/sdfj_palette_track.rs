use crate::{SdfjInterpolation, SdfjPaletteTrackValue};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A track that drives one property of one material.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjPaletteTrack {
    /// Index into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    pub material: u32,

    /// The property's name.
    pub property: String,

    /// How the track moves between keys. Linear when the JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "crate::linear_interpolation"))]
    pub interpolation: SdfjInterpolation,

    /// Key times in seconds.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub times: Vec<f64>,

    /// The keys' values, with a cubic key's tangents around each.
    pub values: Vec<SdfjPaletteTrackValue>,
}
