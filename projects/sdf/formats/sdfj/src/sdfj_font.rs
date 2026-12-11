use crate::SdfjFontData;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A font a `text` shape reads: an entry of
/// [`SdfjRuntimeState::fonts`](crate::SdfjRuntimeState::fonts).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SdfjFont {
    /// The glyphs `data` holds.
    Embedded { name: String, data: SdfjFontData },

    /// A font file at `path`, absolute or relative to the document's
    /// directory. A font collection gives its first face.
    File { name: String, path: String },

    /// The installed face whose family or full name matches `font`, ignoring
    /// case. A family picks its regular face.
    Installed { name: String, font: String },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{SdfjFontData, SdfjMap, SdfjMapEntry};

    #[test]
    fn a_non_finite_kerning_errors_on_write() {
        let data = SdfjFontData {
            kerning: SdfjMap::new(vec![SdfjMapEntry {
                key: "LT".to_owned(),
                value: f64::NAN,
            }]),
            ..SdfjFontData::default()
        };

        assert!(serde_json::to_string(&data).is_err());
    }
}
