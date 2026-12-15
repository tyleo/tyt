use crate::{
    SkyEntry, SkyJsonBackground, SkyJsonFile, SkyJsonSky,
    load::{LoadedSky, LoadedSkyBackground, LoadedSkySprite},
    validation::{validate_sky_json_file, validate_sky_json_sky},
};
use png::{Decoder, Transformations};
use std::{
    io::{Cursor, Error as IOError, ErrorKind, Result as IOResult},
    path::Path,
    result::Result as StdResult,
};

/// Loads `entry`'s sky and its images through `read`. A file's
/// images lie beside it. A sky written in place takes its image paths as
/// they stand.
///
/// Errors if:
///
/// 1. the file fails to read, parse, or validate, or has no such sky
/// 2. a sky written in place fails to validate
/// 3. an image fails to load as a PNG
/// 4. a cube's faces or a sprite's image are not square and one width, or
///    an equirectangular image is not twice as wide as it is tall
pub fn load_sky_entry(
    entry: &SkyEntry,
    read: impl Fn(&Path) -> IOResult<Vec<u8>>,
) -> IOResult<LoadedSky> {
    match entry {
        SkyEntry::File { path, key } => load_file_sky(path, key, read),

        SkyEntry::Embedded { value } => {
            let failed = |message: String| {
                IOError::new(ErrorKind::InvalidData, format!("the sky {message}"))
            };

            validate_sky_json_sky(value).map_err(|error| failed(format!("is invalid: {error}")))?;

            load_sky(value, Path::new(""), &read).map_err(failed)
        }
    }
}

/// The sky `key` of the `*.sky.json` at `path`, read through `read`.
fn load_file_sky(
    path: &Path,
    key: &str,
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

    let skies = &file.main.runtime_state.skies;

    let Some(sky) = skies.get(key) else {
        let keys = (skies.keys())
            .map(|key| format!("`{key}`"))
            .collect::<Vec<_>>();

        return Err(failed(format!(
            "has no sky `{key}`, only {}",
            if keys.is_empty() {
                "none".to_owned()
            } else {
                keys.join(", ")
            }
        )));
    };

    load_sky(sky, path.parent().unwrap_or(Path::new("")), &read).map_err(failed)
}

/// `sky` with its images read through `read` under `directory`, or why it
/// doesn't load.
fn load_sky(
    sky: &SkyJsonSky,
    directory: &Path,
    read: &impl Fn(&Path) -> IOResult<Vec<u8>>,
) -> StdResult<LoadedSky, String> {
    let image = |path: &Path| -> StdResult<(u32, u32, Vec<[u8; 4]>), String> {
        read_png(read, &directory.join(path))
            .map_err(|message| format!("has an image `{}` that {message}", path.display()))
    };

    let square = |path: &Path| -> StdResult<(u32, Vec<[u8; 4]>), String> {
        let (width, height, pixels) = image(path)?;

        if width != height {
            return Err(format!(
                "has an image `{}` that is {width} by {height}, not square",
                path.display()
            ));
        }

        Ok((width, pixels))
    };

    let background = match &sky.background {
        SkyJsonBackground::Cube(cube) => {
            let mut faces = Vec::with_capacity(6);

            for path in cube.faces() {
                let (side, pixels) = square(path)?;

                if let Some(&(face_width, _)) = faces.first()
                    && side != face_width
                {
                    return Err(format!(
                        "has a face `{}` {side} wide, and the cube's first face is {face_width} \
                         wide",
                        path.display()
                    ));
                }

                faces.push((side, pixels));
            }

            let face_width = faces[0].0;
            let faces = faces.into_iter().map(|(_, pixels)| pixels);

            LoadedSkyBackground::Cube {
                face_width,
                faces: <[Vec<[u8; 4]>; 6]>::try_from(faces.collect::<Vec<_>>())
                    .expect("a cube has six faces"),
            }
        }

        SkyJsonBackground::Equirect { image: path } => {
            let (width, height, pixels) = image(path)?;

            if width != 2 * height {
                return Err(format!(
                    "has an equirect `{}` that is {width} by {height}, not twice as wide as tall",
                    path.display()
                ));
            }

            LoadedSkyBackground::Equirect { width, pixels }
        }

        SkyJsonBackground::Color { color } => LoadedSkyBackground::Color { color: color.0 },
    };

    let sprites = (sky.sprites.iter())
        .map(|sprite| {
            let (side, pixels) = square(&sprite.image)?;

            Ok(LoadedSkySprite {
                side,
                pixels,
                width: sprite.width,
                rotation: sprite.rotation,
                sun: sprite.sun,
            })
        })
        .collect::<StdResult<Vec<_>, String>>()?;

    Ok(LoadedSky {
        background,
        strength: sky.strength,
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
