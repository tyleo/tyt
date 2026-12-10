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
    use crate::{
        SdfjFont, SdfjFontData, SdfjGlyph, SdfjGlyphContour, SdfjGlyphSegment, SdfjMap,
        SdfjMapEntry,
    };
    use serde_json::json;

    #[test]
    fn an_embedded_font_round_trips_its_glyphs_and_kerning() {
        let font = SdfjFont::Embedded {
            name: "sign".to_owned(),
            data: SdfjFontData {
                units_per_em: 1000.0,
                cap_height: 700.0,
                glyphs: SdfjMap::new(vec![SdfjMapEntry {
                    key: "L".to_owned(),
                    value: SdfjGlyph {
                        advance: 500.0,
                        contours: vec![SdfjGlyphContour {
                            start: [0.0, 0.0],
                            segments: vec![
                                SdfjGlyphSegment::Line { to: [0.0, 700.0] },
                                SdfjGlyphSegment::Quadratic {
                                    control: [50.0, 350.0],
                                    to: [100.0, 0.0],
                                },
                                SdfjGlyphSegment::Cubic {
                                    control1: [80.0, 20.0],
                                    control2: [40.0, 20.0],
                                    to: [0.0, 0.0],
                                },
                            ],
                        }],
                    },
                }]),
                kerning: SdfjMap::new(vec![SdfjMapEntry {
                    key: "LT".to_owned(),
                    value: -80.0,
                }]),
            },
        };

        let json = json!({
            "kind": "embedded",
            "name": "sign",
            "data": {
                "unitsPerEm": 1000.0,
                "capHeight": 700.0,
                "glyphs": {
                    "L": {
                        "advance": 500.0,
                        "contours": [
                            {
                                "start": [0.0, 0.0],
                                "segments": [
                                    { "kind": "line", "to": [0.0, 700.0] },
                                    {
                                        "kind": "quadratic",
                                        "control": [50.0, 350.0],
                                        "to": [100.0, 0.0],
                                    },
                                    {
                                        "kind": "cubic",
                                        "control1": [80.0, 20.0],
                                        "control2": [40.0, 20.0],
                                        "to": [0.0, 0.0],
                                    },
                                ],
                            },
                        ],
                    },
                },
                "kerning": { "LT": -80.0 },
            },
        });

        assert_eq!(serde_json::to_value(&font).unwrap(), json);

        assert_eq!(serde_json::from_value::<SdfjFont>(json).unwrap(), font);
    }

    #[test]
    fn a_file_and_an_installed_font_round_trip_their_source() {
        for (font, json) in [
            (
                SdfjFont::File {
                    name: "label".to_owned(),
                    path: "../fonts/plex.otf".to_owned(),
                },
                json!({ "kind": "file", "name": "label", "path": "../fonts/plex.otf" }),
            ),
            (
                SdfjFont::Installed {
                    name: "sign".to_owned(),
                    font: "Futura".to_owned(),
                },
                json!({ "kind": "installed", "name": "sign", "font": "Futura" }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&font).unwrap(), json);

            assert_eq!(serde_json::from_value::<SdfjFont>(json).unwrap(), font);
        }
    }

    #[test]
    fn a_font_holding_another_kind_s_key_fails_to_read() {
        let data = json!({ "unitsPerEm": 1000, "capHeight": 700, "glyphs": {}, "kerning": {} });

        for json in [
            json!({ "kind": "embedded", "name": "sign" }),
            json!({ "kind": "embedded", "name": "sign", "font": "Futura", "data": data }),
            json!({ "kind": "file", "name": "label", "path": "plex.otf", "data": data }),
            json!({ "kind": "installed", "name": "sign", "font": "Futura", "data": data }),
        ] {
            assert!(serde_json::from_value::<SdfjFont>(json).is_err());
        }
    }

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
