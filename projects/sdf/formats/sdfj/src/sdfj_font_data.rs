use crate::{SdfjGlyph, SdfjMap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The glyphs and kerning of an embedded [`SdfjFont`](crate::SdfjFont), in
/// font units.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjFontData {
    /// The units in the font's em.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub units_per_em: f64,

    /// The height of a capital letter.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub cap_height: f64,

    /// The glyph of each character, keyed by the character. A character the
    /// font lacks has no entry.
    #[cfg_attr(feature = "serde", serde(default))]
    pub glyphs: SdfjMap<SdfjGlyph>,

    /// The adjustment the font adds to a character's advance when another
    /// follows it, keyed by the two characters of the pair. A pair without an
    /// entry isn't kerned.
    #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
    pub kerning: SdfjMap<f64>,
}
