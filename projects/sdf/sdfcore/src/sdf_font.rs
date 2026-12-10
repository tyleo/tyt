use crate::SdfFontData;

/// A font a `text` shape reads: an entry of
/// [`SdfState::fonts`](crate::SdfState::fonts).
#[derive(Clone, Debug, PartialEq)]
pub enum SdfFont {
    /// The glyphs `data` holds.
    Embedded { name: String, data: SdfFontData },

    /// A font file at `path`, absolute or relative to the document's
    /// directory. A font collection gives its first face.
    File { name: String, path: String },

    /// The installed face whose family or full name matches `font`, ignoring
    /// case. A family picks its regular face.
    Installed { name: String, font: String },
}

impl SdfFont {
    /// The font's glyphs and kerning. `None` for a font that is not embedded.
    pub fn data(&self) -> Option<&SdfFontData> {
        match self {
            SdfFont::Embedded { data, .. } => Some(data),
            SdfFont::File { .. } | SdfFont::Installed { .. } => None,
        }
    }

    /// The name that identifies the font in errors.
    pub fn name(&self) -> &str {
        match self {
            SdfFont::Embedded { name, .. }
            | SdfFont::File { name, .. }
            | SdfFont::Installed { name, .. } => name,
        }
    }
}
