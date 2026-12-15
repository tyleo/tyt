use crate::{
    SkyJsonBackground, SkyJsonFile,
    validation::{Error, Result, validate_sky_json_sky},
};

/// Checks `file` against the format's rules, and fails on the first finding:
///
/// 1. the version is [`SkyJsonFile::VERSION`]
/// 2. each sky's key is not empty
/// 3. each image's path is relative and not empty
/// 4. each sky passes [`validate_sky_json_sky`]
///
/// The images go unread here.
pub fn validate_sky_json_file(file: &SkyJsonFile) -> Result<()> {
    if file.version != SkyJsonFile::VERSION {
        return invalid(format!(
            "version {} is not {}, the only version this reader knows",
            file.version,
            SkyJsonFile::VERSION
        ));
    }

    for (key, sky) in &file.main.runtime_state.skies {
        if key.is_empty() {
            return invalid("a sky's key is empty".to_owned());
        }

        let background = match &sky.background {
            SkyJsonBackground::Cube(cube) => cube.faces().to_vec(),
            SkyJsonBackground::Equirect { image } => vec![image.as_path()],
            SkyJsonBackground::Color { .. } => Vec::new(),
        };

        let sprites = sky.sprites.iter().map(|sprite| sprite.image.as_path());

        for path in background.into_iter().chain(sprites) {
            if path.as_os_str().is_empty() || path.is_absolute() {
                return invalid(format!(
                    "sky `{key}`: the image `{}` is not a relative path",
                    path.display()
                ));
            }
        }

        validate_sky_json_sky(sky)
            .map_err(|Error::Invalid(message)| Error::Invalid(format!("sky `{key}`: {message}")))?;
    }

    Ok(())
}

fn invalid(message: String) -> Result<()> {
    Err(Error::Invalid(message))
}

#[cfg(test)]
mod tests {
    use crate::{
        SkyColor, SkyJsonBackground, SkyJsonFile, SkyJsonMain, SkyJsonRuntimeState, SkyJsonSky,
        SkyJsonSprite,
        validation::{Error, validate_sky_json_file},
    };
    use std::{collections::BTreeMap, path::PathBuf};

    /// A valid document: a sky `noon` of one color with a sun.
    fn file() -> SkyJsonFile {
        SkyJsonFile {
            version: SkyJsonFile::VERSION,
            main: SkyJsonMain {
                runtime_state: SkyJsonRuntimeState {
                    skies: BTreeMap::from([(
                        "noon".to_owned(),
                        SkyJsonSky {
                            background: SkyJsonBackground::Color {
                                color: SkyColor([158, 198, 234, 255]),
                            },
                            strength: 1.0,
                            sprites: vec![SkyJsonSprite {
                                image: PathBuf::from("noon/sun.png"),
                                width: 8.0,
                                rotation: [0.0, 0.0, 0.0, 1.0],
                                sun: true,
                            }],
                        },
                    )]),
                },
            },
        }
    }

    /// The message validating `file` after `change` to its sky fails with.
    fn finding(change: impl FnOnce(&mut SkyJsonSky)) -> String {
        let mut file = file();
        change(file.main.runtime_state.skies.get_mut("noon").unwrap());

        match validate_sky_json_file(&file) {
            Err(Error::Invalid(message)) => message,
            Ok(()) => panic!("the document passed"),
        }
    }

    #[test]
    fn a_valid_document_passes() {
        assert_eq!(validate_sky_json_file(&file()), Ok(()));
    }

    #[test]
    fn each_broken_rule_names_its_sky() {
        let mut file = file();
        file.version = 1;
        assert!(
            validate_sky_json_file(&file)
                .unwrap_err()
                .to_string()
                .starts_with("version 1")
        );

        assert_eq!(
            finding(|sky| sky.sprites[0].image = PathBuf::from("/sky/sun.png")),
            "sky `noon`: the image `/sky/sun.png` is not a relative path"
        );
        assert!(finding(|sky| sky.strength = f64::NAN).starts_with("sky `noon`: the strength NaN"));
        assert!(
            finding(|sky| sky.sprites[0].width = 180.0)
                .starts_with("sky `noon`: sprite 0's width 180")
        );
        assert!(
            finding(|sky| sky.sprites[0].rotation = [0.0; 4])
                .starts_with("sky `noon`: sprite 0 has a rotation 0 long")
        );
        assert_eq!(
            finding(|sky| sky.sprites.push(sky.sprites[0].clone())),
            "sky `noon`: 2 sprites are its sun, and a sky has at most one"
        );
    }
}
