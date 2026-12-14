use crate::{
    SkyJsonBackground, SkyJsonFile,
    validation::{Error, Result},
};
use std::path::Path;

/// How far a sprite's rotation may stray from unit length.
const UNIT_TOLERANCE: f64 = 1e-6;

/// Checks `file` against the format's rules for references and ranges, and
/// fails on the first finding:
///
/// 1. the version is [`SkyJsonFile::VERSION`]
/// 2. each image's path is relative and not empty
/// 3. each index a background, sprite, sky, or name holds lies within its
///    table
/// 4. each name is not empty
/// 5. each sprite's width lies above `0` and below `180` degrees, each sky's
///    strength is finite and zero or more, and each placed sprite's rotation
///    is a unit quaternion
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

    let state = &file.main.runtime_state;

    for (index, image) in state.images.iter().enumerate() {
        if image.path.is_empty() || Path::new(&image.path).is_absolute() {
            return invalid(format!(
                "image {index}'s path `{}` is not a relative path",
                image.path
            ));
        }
    }

    let within = |what: String, table: &str, index: usize, length: usize| {
        if index < length {
            Ok(())
        } else {
            invalid(format!(
                "{what} names {table} {index}, and the document holds {length}"
            ))
        }
    };

    for (index, background) in state.backgrounds.iter().enumerate() {
        let images = match background {
            SkyJsonBackground::Cube(cube) => cube.faces().to_vec(),
            SkyJsonBackground::Equirect { image } => vec![*image],
        };

        for image in images {
            within(
                format!("background {index}"),
                "image",
                image,
                state.images.len(),
            )?;
        }
    }

    for (index, sprite) in state.sprites.iter().enumerate() {
        within(
            format!("sprite {index}"),
            "image",
            sprite.image,
            state.images.len(),
        )?;

        if !(sprite.width > 0.0 && sprite.width < 180.0) {
            return invalid(format!(
                "sprite {index}'s width {} is not above 0 and below 180 degrees",
                sprite.width
            ));
        }
    }

    for (index, sky) in state.skies.iter().enumerate() {
        within(
            format!("sky {index}"),
            "background",
            sky.background,
            state.backgrounds.len(),
        )?;

        if !(sky.strength.is_finite() && sky.strength >= 0.0) {
            return invalid(format!(
                "sky {index}'s strength {} is not finite and zero or more",
                sky.strength
            ));
        }

        for (place, placed) in sky.sprites.iter().enumerate() {
            within(
                format!("sky {index}'s sprite {place}"),
                "sprite",
                placed.sprite,
                state.sprites.len(),
            )?;

            let length = placed
                .rotation
                .iter()
                .map(|part| part * part)
                .sum::<f64>()
                .sqrt();

            // A NaN part fails here too.
            let unit = (length - 1.0).abs() <= UNIT_TOLERANCE;

            if !unit {
                return invalid(format!(
                    "sky {index}'s sprite {place} has a rotation {} long, not a unit quaternion",
                    length
                ));
            }
        }
    }

    let names = [
        ("sky", &state.names.skies, state.skies.len()),
        ("sprite", &state.names.sprites, state.sprites.len()),
    ];

    for (table, names, length) in names {
        for (name, &index) in names {
            if name.is_empty() {
                return invalid(format!("an empty name names {table} {index}"));
            }

            within(format!("the name `{name}`"), table, index, length)?;
        }
    }

    Ok(())
}

fn invalid(message: String) -> Result<()> {
    Err(Error::Invalid(message))
}

#[cfg(test)]
mod tests {
    use crate::{
        SkyJsonBackground, SkyJsonCube, SkyJsonFile, SkyJsonImage, SkyJsonMain, SkyJsonNames,
        SkyJsonRuntimeState, SkyJsonSky, SkyJsonSkySprite, SkyJsonSprite,
        validation::{Error, validate_sky_json_file},
    };
    use std::collections::BTreeMap;

    /// A valid document: one cube of one image, and a sky with one sprite.
    fn file() -> SkyJsonFile {
        SkyJsonFile {
            version: 1,
            main: SkyJsonMain {
                runtime_state: SkyJsonRuntimeState {
                    images: vec![
                        SkyJsonImage {
                            path: "noon/face.png".to_owned(),
                        },
                        SkyJsonImage {
                            path: "noon/sun.png".to_owned(),
                        },
                    ],
                    backgrounds: vec![SkyJsonBackground::Cube(SkyJsonCube {
                        pos_x: 0,
                        neg_x: 0,
                        pos_y: 0,
                        neg_y: 0,
                        pos_z: 0,
                        neg_z: 0,
                    })],
                    sprites: vec![SkyJsonSprite {
                        image: 1,
                        width: 8.0,
                    }],
                    skies: vec![SkyJsonSky {
                        background: 0,
                        strength: 1.0,
                        sprites: vec![SkyJsonSkySprite {
                            sprite: 0,
                            rotation: [0.0, 0.0, 0.0, 1.0],
                        }],
                    }],
                    names: SkyJsonNames {
                        skies: BTreeMap::from([("noon".to_owned(), 0)]),
                        sprites: BTreeMap::from([("sun".to_owned(), 0)]),
                    },
                },
            },
        }
    }

    /// The message validating `file` after `change` fails with.
    fn finding(change: impl FnOnce(&mut SkyJsonFile)) -> String {
        let mut file = file();
        change(&mut file);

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
    fn each_broken_rule_names_its_entry() {
        assert!(finding(|file| file.version = 2).starts_with("version 2"));
        assert!(
            finding(|file| file.main.runtime_state.images[0].path = "/sky/face.png".to_owned())
                .starts_with("image 0's path")
        );
        assert_eq!(
            finding(|file| {
                file.main.runtime_state.backgrounds[0] = SkyJsonBackground::Equirect { image: 2 }
            }),
            "background 0 names image 2, and the document holds 2"
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.sprites[0].image = 5),
            "sprite 0 names image 5, and the document holds 2"
        );
        assert!(
            finding(|file| file.main.runtime_state.sprites[0].width = 180.0)
                .starts_with("sprite 0's width 180")
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.skies[0].background = 1),
            "sky 0 names background 1, and the document holds 1"
        );
        assert!(
            finding(|file| file.main.runtime_state.skies[0].strength = f64::NAN)
                .starts_with("sky 0's strength NaN")
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.skies[0].sprites[0].sprite = 1),
            "sky 0's sprite 0 names sprite 1, and the document holds 1"
        );
        assert!(
            finding(|file| file.main.runtime_state.skies[0].sprites[0].rotation = [0.0; 4])
                .starts_with("sky 0's sprite 0 has a rotation 0 long")
        );
        assert_eq!(
            finding(|file| {
                file.main
                    .runtime_state
                    .names
                    .skies
                    .insert("dusk".to_owned(), 3);
            }),
            "the name `dusk` names sky 3, and the document holds 1"
        );
        assert_eq!(
            finding(|file| {
                file.main
                    .runtime_state
                    .names
                    .sprites
                    .insert(String::new(), 0);
            }),
            "an empty name names sprite 0"
        );
    }
}
