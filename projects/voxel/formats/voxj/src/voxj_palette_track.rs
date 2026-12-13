#[cfg(feature = "serde")]
use crate::serialize_finite_numbers;
use crate::{VoxjInterpolation, VoxjPaletteTrackValue};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A track that drives one property of one material.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct VoxjPaletteTrack {
    /// Index into
    /// [`VoxjRuntimeState::palettes`](crate::VoxjRuntimeState::palettes).
    pub palette: usize,

    /// Index into the palette's `materials`.
    pub material: usize,

    /// Index into the palette's `properties`.
    pub property: usize,

    /// How the track moves between keys.
    pub interpolation: VoxjInterpolation,

    /// Key times in seconds.
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_numbers"))]
    pub times: Vec<f64>,

    /// The keys' values.
    /// [`VoxjValuePool::read_palette_track_values`](crate::VoxjValuePool::read_palette_track_values)
    /// reads them as the property's kind.
    pub values: Vec<VoxjPaletteTrackValue>,
}
