use crate::SdfGlyph;
use std::collections::BTreeMap;

/// The glyphs and kerning of an embedded [`SdfFont`](crate::SdfFont), in font
/// units.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdfFontData {
    /// The units in the font's em.
    pub units_per_em: f64,

    /// The height of a capital letter.
    pub cap_height: f64,

    /// The glyph of each character the font holds. A character the font lacks
    /// has no entry.
    pub glyphs: BTreeMap<char, SdfGlyph>,

    /// The adjustment the font adds to the first character's advance when the
    /// second follows it. A pair without an entry takes none.
    pub kerning: BTreeMap<(char, char), f64>,
}
