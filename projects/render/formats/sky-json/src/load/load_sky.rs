use crate::{
    SkyJsonBackground, SkyJsonFile,
    load::{LoadedSky, LoadedSkyBackground, LoadedSkySprite},
    validation::validate_sky_json_file,
};
use png::{Decoder, Transformations};
use std::{
    collections::BTreeMap,
    io::{Cursor, Error as IOError, ErrorKind, Result as IOResult},
    path::Path,
    result::Result as StdResult,
};

/// Loads the sky named `sky` from the `*.sky.json` at `path` and the images
/// beside it.
///
/// 1. `follow`: maps a sprite's name to a light the sprite follows in place
///    of its rotation, which [`LoadedSkySprite::light`] carries
/// 2. `read`: reads every file the load opens
///
/// Errors if:
///
/// 1. the file fails to read, parse, or validate
/// 2. the file has no such sky
/// 3. `follow` holds a sprite the file lacks, or one the sky places other
///    than once
/// 4. an image fails to load as a PNG
/// 5. a cube's faces or a sprite's image are not square and one width, or
///    an equirectangular image is not twice as wide as it is tall
pub fn load_sky(
    path: &Path,
    sky: &str,
    follow: &BTreeMap<String, u32>,
    read: impl Fn(&Path) -> IOResult<Vec<u8>>,
) -> IOResult<LoadedSky> {
    let failed = |message: String| {
        IOError::new(
            ErrorKind::InvalidData,
            format!("the sky file `{}` {message}", path.display()),
        )
    };

    let bytes = read(path).map_err(|error| {
        IOError::new(
            error.kind(),
            format!("the sky file `{}` failed to load: {error}", path.display()),
        )
    })?;

    let file: SkyJsonFile = serde_json::from_slice(&bytes)
        .map_err(|error| failed(format!("failed to parse: {error}")))?;

    validate_sky_json_file(&file).map_err(|error| failed(format!("is invalid: {error}")))?;

    let state = &file.main.runtime_state;

    let Some(&sky_index) = state.names.skies.get(sky) else {
        let names = (state.names.skies.keys())
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>();

        return Err(failed(format!(
            "names no sky `{sky}`, only {}",
            if names.is_empty() {
                "none".to_owned()
            } else {
                names.join(", ")
            }
        )));
    };

    let placed = &state.skies[sky_index];
    let directory = path.parent().unwrap_or(Path::new(""));

    // An image's path, width, height, and pixels.
    let image = |index: usize| -> IOResult<(&str, u32, u32, Vec<[u8; 4]>)> {
        let path = &state.images[index].path;
        let (width, height, pixels) = read_png(&read, &directory.join(path))
            .map_err(|message| failed(format!("has an image `{path}` that {message}")))?;

        Ok((path, width, height, pixels))
    };

    let square = |index: usize| -> IOResult<(&str, u32, Vec<[u8; 4]>)> {
        let (path, width, height, pixels) = image(index)?;

        if width != height {
            return Err(failed(format!(
                "has an image `{path}` that is {width} by {height}, not square"
            )));
        }

        Ok((path, width, pixels))
    };

    let background = match &state.backgrounds[placed.background] {
        SkyJsonBackground::Cube(cube) => {
            let mut faces = Vec::with_capacity(6);

            for index in cube.faces() {
                let (path, side, pixels) = square(index)?;

                if let Some(&(_, face_width, _)) = faces.first()
                    && side != face_width
                {
                    return Err(failed(format!(
                        "has a face `{path}` {side} wide, and the cube's first face is {face_width} wide"
                    )));
                }

                faces.push((path, side, pixels));
            }

            let face_width = faces[0].1;
            let faces = faces.into_iter().map(|(_, _, pixels)| pixels);

            LoadedSkyBackground::Cube {
                face_width,
                faces: <[Vec<[u8; 4]>; 6]>::try_from(faces.collect::<Vec<_>>())
                    .expect("a cube has six faces"),
            }
        }

        &SkyJsonBackground::Equirect { image: index } => {
            let (path, width, height, pixels) = image(index)?;

            if width != 2 * height {
                return Err(failed(format!(
                    "has an equirect `{path}` that is {width} by {height}, not twice as wide as tall"
                )));
            }

            LoadedSkyBackground::Equirect { width, pixels }
        }
    };

    let mut lights = BTreeMap::new();

    for (name, &light) in follow {
        let Some(&sprite) = state.names.sprites.get(name) else {
            return Err(failed(format!("names no sprite `{name}` for `follow`")));
        };

        let places = (placed.sprites.iter())
            .filter(|placed| placed.sprite == sprite)
            .count();

        if places != 1 {
            return Err(failed(format!(
                "places the sprite `{name}` {places} times in the sky `{sky}`, and `follow` \
                 takes a sprite placed once"
            )));
        }

        lights.insert(sprite, light);
    }

    let sprites = (placed.sprites.iter())
        .map(|placed| {
            let sprite = &state.sprites[placed.sprite];
            let (_, side, pixels) = square(sprite.image)?;

            Ok(LoadedSkySprite {
                side,
                pixels,
                width: sprite.width,
                rotation: placed.rotation,
                light: lights.get(&placed.sprite).copied(),
            })
        })
        .collect::<IOResult<Vec<_>>>()?;

    Ok(LoadedSky {
        background,
        strength: placed.strength,
        sprites,
    })
}

/// The width, height, and RGBA pixels of the PNG at `path`, or why it
/// doesn't load.
fn read_png(
    read: impl Fn(&Path) -> IOResult<Vec<u8>>,
    path: &Path,
) -> StdResult<(u32, u32, Vec<[u8; 4]>), String> {
    let bytes = read(path).map_err(|error| format!("failed to load: {error}"))?;
    let not_png = |error: &dyn ToString| format!("failed to load as a PNG: {}", error.to_string());

    let mut decoder = Decoder::new(Cursor::new(bytes));

    // Paletted, sub-8-bit, and 16-bit images come down to 8-bit channels.
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);

    let mut reader = decoder.read_info().map_err(|error| not_png(&error))?;
    let size = (reader.output_buffer_size()).ok_or_else(|| not_png(&"it is too large"))?;
    let mut buffer = vec![0; size];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| not_png(&error))?;

    let pixels = (buffer[..info.buffer_size()].chunks_exact(info.color_type.samples()))
        .map(|cell| match *cell {
            [gray] => [gray, gray, gray, u8::MAX],
            [gray, alpha] => [gray, gray, gray, alpha],
            [red, green, blue] => [red, green, blue, u8::MAX],
            [red, green, blue, alpha] => [red, green, blue, alpha],
            _ => unreachable!("a PNG's pixel holds 1 to 4 samples"),
        })
        .collect();

    Ok((info.width, info.height, pixels))
}
