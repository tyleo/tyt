use crate::{DecodeFont, Error, FindInstalledFont, ReadFontFile, Result, SdfjFontFile};
use sdfj::{SdfjFile, SdfjFont, SdfjShape2d};
use std::{collections::BTreeSet, path::Path};

/// Embeds each font `file` reads from a font file or an installed face, with
/// the glyphs the font holds for its `text` shapes' characters. A font file's
/// path resolves against `directory`. Errors on a font that fails to load.
pub fn embed_sdfj_fonts<D: DecodeFont + FindInstalledFont + ReadFontFile>(
    dependencies: &D,
    mut file: SdfjFile,
    directory: &Path,
) -> Result<SdfjFile> {
    let state = &mut file.main.runtime_state;

    let mut characters = vec![BTreeSet::new(); state.fonts.len()];
    for (index, shape) in state.shapes2d.iter().enumerate() {
        if let SdfjShape2d::Text { font, string, .. } = shape {
            usize::try_from(*font)
                .ok()
                .and_then(|font_index| characters.get_mut(font_index))
                .ok_or_else(|| {
                    Error::Font(format!(
                        "`shapes2d[{index}]` reads the font {font}, past the end of `fonts`"
                    ))
                })?
                .extend(string.chars());
        }
    }

    for (font, characters) in state.fonts.iter_mut().zip(&characters) {
        let (name, font_file) = match font {
            SdfjFont::Embedded { .. } => continue,

            SdfjFont::File { name, path } => {
                let path = directory.join(path);
                let data = dependencies.read_font_file(&path).map_err(|error| {
                    Error::Font(format!(
                        "the font `{name}` failed to read `{}`: {error}",
                        path.display()
                    ))
                })?;

                (name, SdfjFontFile { data, index: 0 })
            }

            SdfjFont::Installed { name, font } => {
                let font_file = dependencies
                    .find_installed_font(font)
                    .map_err(|error| {
                        Error::Font(format!(
                            "the font `{name}` failed to open the installed `{font}`: {error}"
                        ))
                    })?
                    .ok_or_else(|| {
                        Error::Font(format!(
                            "the font `{name}` asks for `{font}`, which no installed face takes \
                             as its family or full name"
                        ))
                    })?;

                (name, font_file)
            }
        };

        let data = dependencies
            .decode_font(&font_file, characters)
            .map_err(|error| Error::Font(format!("the font `{name}` does not decode: {error}")))?;

        *font = SdfjFont::Embedded {
            name: name.clone(),
            data,
        };
    }

    Ok(file)
}

#[cfg(test)]
mod tests {
    use crate::{DecodeFont, FindInstalledFont, ReadFontFile, SdfjFontFile, embed_sdfj_fonts};
    use sdfj::{
        SdfjFile, SdfjFont, SdfjFontData, SdfjGlyph, SdfjMain, SdfjMap, SdfjMapEntry,
        SdfjRuntimeState, SdfjShape2d, SdfjTextAlign, SdfjVersion,
    };
    use std::{
        collections::BTreeSet,
        io::{Error as IOError, ErrorKind, Result as IOResult},
        path::Path,
    };

    /// One font file and one installed family. A face decodes its index as the
    /// units per em.
    struct Fonts;

    impl ReadFontFile for Fonts {
        fn read_font_file(&self, path: &Path) -> IOResult<Vec<u8>> {
            match path.to_str() {
                Some("/repo/models/../fonts/plex.otf") => Ok(b"plex".to_vec()),
                _ => Err(IOError::from(ErrorKind::NotFound)),
            }
        }
    }

    impl FindInstalledFont for Fonts {
        fn find_installed_font(&self, font: &str) -> Result<Option<SdfjFontFile>, String> {
            Ok((font == "Test Sans").then(|| SdfjFontFile {
                data: b"test sans".to_vec(),
                index: 2,
            }))
        }
    }

    impl DecodeFont for Fonts {
        fn decode_font(
            &self,
            file: &SdfjFontFile,
            characters: &BTreeSet<char>,
        ) -> Result<SdfjFontData, String> {
            if characters.contains(&'!') {
                return Err("the face holds no outlines".to_owned());
            }

            Ok(SdfjFontData {
                units_per_em: f64::from(file.index),
                cap_height: 700.0,
                glyphs: SdfjMap::new(
                    characters
                        .iter()
                        .filter(|character| **character != '?')
                        .map(|character| SdfjMapEntry {
                            key: character.to_string(),
                            value: SdfjGlyph::default(),
                        })
                        .collect(),
                ),
                kerning: SdfjMap::default(),
            })
        }
    }

    fn text(font: u32, string: &str) -> SdfjShape2d {
        SdfjShape2d::Text {
            font,
            string: string.to_owned(),
            size: 0.1,
            align: SdfjTextAlign::Start,
        }
    }

    fn file(path: &str) -> SdfjFont {
        SdfjFont::File {
            name: "label".to_owned(),
            path: path.to_owned(),
        }
    }

    fn installed(font: &str) -> SdfjFont {
        SdfjFont::Installed {
            name: "sign".to_owned(),
            font: font.to_owned(),
        }
    }

    /// The fonts of a document in `/repo/models` holding `fonts` and
    /// `shapes2d` after embedding, or the error message.
    fn embed(fonts: Vec<SdfjFont>, shapes2d: Vec<SdfjShape2d>) -> Result<Vec<SdfjFont>, String> {
        let file = SdfjFile {
            version: SdfjVersion,
            main: SdfjMain {
                runtime_state: SdfjRuntimeState {
                    shapes2d,
                    fonts,
                    ..SdfjRuntimeState::default()
                },
            },
        };

        embed_sdfj_fonts(&Fonts, file, Path::new("/repo/models"))
            .map(|file| file.main.runtime_state.fonts)
            .map_err(|error| error.to_string())
    }

    /// The name, units per em, and characters of an embedded `font`.
    fn embedded(font: &SdfjFont) -> (&str, f64, String) {
        let SdfjFont::Embedded { name, data } = font else {
            panic!("the font is embedded");
        };
        let characters = data.glyphs.entries().iter().map(|glyph| &*glyph.key);

        (name, data.units_per_em, characters.collect())
    }

    #[test]
    fn each_font_embeds_its_glyphs_for_the_texts_reading_it() {
        let fonts = embed(
            vec![file("../fonts/plex.otf"), installed("Test Sans")],
            vec![text(1, "OPEN?"), text(0, "Mon"), text(1, "NOW")],
        )
        .unwrap();

        assert_eq!(embedded(&fonts[0]), ("label", 0.0, "Mno".to_owned()));
        assert_eq!(embedded(&fonts[1]), ("sign", 2.0, "ENOPW".to_owned()));
    }

    #[test]
    fn an_embedded_font_stays_as_written() {
        let kept = SdfjFont::Embedded {
            name: "sign".to_owned(),
            data: SdfjFontData::default(),
        };

        let fonts = embed(
            vec![kept.clone(), installed("Test Sans")],
            vec![text(0, "?")],
        );

        assert_eq!(fonts.as_ref().map(|fonts| &fonts[0]), Ok(&kept));
        assert_eq!(embedded(&fonts.unwrap()[1]), ("sign", 2.0, String::new()));
    }

    #[test]
    fn a_font_that_fails_to_load_errors() {
        let error = embed(vec![file("plex.otf")], Vec::new()).unwrap_err();
        assert!(
            error.starts_with("the font `label` failed to read `/repo/models/plex.otf`"),
            "{error}"
        );

        assert_eq!(
            embed(vec![installed("Test Serif")], Vec::new()).unwrap_err(),
            "the font `sign` asks for `Test Serif`, which no installed face takes as its family \
             or full name"
        );

        let sign = || vec![installed("Test Sans")];
        assert_eq!(
            embed(sign(), vec![text(0, "!")]).unwrap_err(),
            "the font `sign` does not decode: the face holds no outlines"
        );
        assert_eq!(
            embed(sign(), vec![text(1, "OPEN")]).unwrap_err(),
            "`shapes2d[0]` reads the font 1, past the end of `fonts`"
        );
    }
}
