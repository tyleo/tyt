use crate::SdfjGlyphContour;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A character's glyph in a font, in font units.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjGlyph {
    /// How far the next character starts along the line.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub advance: f64,

    /// The glyph's closed contours. Empty when the JSON omits them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub contours: Vec<SdfjGlyphContour>,
}
