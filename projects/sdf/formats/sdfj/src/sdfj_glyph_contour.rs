use crate::SdfjGlyphSegment;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A closed contour of a glyph. The segments run from `start`, each from where
/// the one before it ends, and the contour closes back to `start`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjGlyphContour {
    /// The point the contour starts at.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub start: [f64; 2],

    /// The contour's segments.
    pub segments: Vec<SdfjGlyphSegment>,
}
