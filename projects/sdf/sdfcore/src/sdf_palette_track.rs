use crate::{BSdfMaterial, SdfInterpolation, SdfPaletteTrackValue};
use branded_id::U32Id;

/// A track that drives one property of one material.
#[derive(Clone, Debug, PartialEq)]
pub struct SdfPaletteTrack {
    /// The material it drives: a `material` entry, never a shade.
    pub material_id: U32Id<BSdfMaterial>,

    /// The property's name.
    pub property: String,

    /// How it moves between keys.
    pub interpolation: SdfInterpolation,

    /// Key times in seconds.
    pub times: Vec<f64>,

    /// The keys' values, with a cubic key's tangents around each.
    pub values: Vec<SdfPaletteTrackValue>,
}
