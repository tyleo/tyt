use crate::{ReadFile, Result};
use branded_id::U32Id;
use image::{ImageFormat, Rgba};
use serde::Deserialize;
use sky_json::{SkyJsonFile, validation::validate_sky_json_file};
use std::{
    collections::BTreeMap,
    io::{Error as IOError, ErrorKind},
    path::{Path, PathBuf},
    result::Result as StdResult,
};
use ty_math::{TyQuaternionF64, TySrgbaU8};
use voxsmith::operations::object::{Rotation, SkyRecord, SkySpritePlacement, SkySpriteRecord};

/// A profile's sky: one sky of a `*.sky.json`. No flag mirrors it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkyEntry {
    /// The `*.sky.json`, relative to the directory of the `.vxlconfig`
    /// holding the profile.
    pub(crate) path: PathBuf,

    /// The sky's name in the file.
    pub(crate) sky: String,

    /// The sprites that follow lights of the rig: each sprite's name in the
    /// file to the index of a directional light. Every other sprite keeps
    /// the file's rotation.
    #[serde(default)]
    pub(crate) follow: BTreeMap<String, u32>,
}

impl SkyEntry {
    /// The sky in voxsmith's shape, its file and images read through
    /// `files`.
    ///
    /// Errors if:
    ///
    /// 1. the file fails to read, parse, or validate
    /// 2. the file has no such sky
    /// 3. the file lacks a sprite `follow` names, or the sky places it other
    ///    than once
    /// 4. an image fails to load as a PNG
    /// 5. a cube's faces or a sprite's image are not square and one width
    pub(crate) fn into_record(self, files: &impl ReadFile) -> Result<SkyRecord> {
        let failed = |message: String| {
            IOError::new(
                ErrorKind::InvalidData,
                format!("the sky file `{}` {message}", self.path.display()),
            )
        };

        let bytes = ReadFile::read_file(files, &self.path).map_err(|error| {
            IOError::new(
                error.kind(),
                format!(
                    "the sky file `{}` failed to load: {error}",
                    self.path.display()
                ),
            )
        })?;

        let file: SkyJsonFile = serde_json::from_slice(&bytes)
            .map_err(|error| failed(format!("failed to parse: {error}")))?;

        validate_sky_json_file(&file).map_err(|error| failed(format!("is invalid: {error}")))?;

        let state = &file.main.runtime_state;

        let Some(&sky_index) = state.names.skies.get(&self.sky) else {
            let names = (state.names.skies.keys())
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>();

            return Err(failed(format!(
                "names no sky `{}`, only {}",
                self.sky,
                if names.is_empty() {
                    "none".to_owned()
                } else {
                    names.join(", ")
                }
            ))
            .into());
        };

        let sky = &state.skies[sky_index];
        let directory = self.path.parent().unwrap_or(Path::new(""));
        let image = |index: usize| -> Result<(String, u32, Vec<TySrgbaU8>)> {
            let path = &state.images[index].path;
            let (side, pixels) = read_square_png(files, &directory.join(path))
                .map_err(|message| failed(format!("has an image `{path}` that {message}")))?;

            Ok((path.clone(), side, pixels))
        };

        let mut faces = Vec::with_capacity(6);

        for index in state.cubes[sky.cube].faces() {
            let (path, side, pixels) = image(index)?;

            if let Some(&(_, face_width, _)) = faces.first()
                && side != face_width
            {
                return Err(failed(format!(
                    "has a face `{path}` {side} wide, and the cube's first face is {face_width} wide"
                ))
                .into());
            }

            faces.push((path, side, pixels));
        }

        let face_width = faces[0].1;
        let faces = faces
            .into_iter()
            .map(|(_, _, pixels)| pixels)
            .collect::<Vec<_>>();
        let faces = <[Vec<TySrgbaU8>; 6]>::try_from(faces).expect("a cube has six faces");

        let mut lights = BTreeMap::new();

        for (name, &light) in &self.follow {
            let Some(&sprite) = state.names.sprites.get(name) else {
                return Err(failed(format!("names no sprite `{name}` for `follow`")).into());
            };

            let places = sky
                .sprites
                .iter()
                .filter(|placed| placed.sprite == sprite)
                .count();

            if places != 1 {
                return Err(failed(format!(
                    "places the sprite `{name}` {places} times in the sky `{}`, and `follow` \
                     takes a sprite placed once",
                    self.sky
                ))
                .into());
            }

            lights.insert(sprite, light);
        }

        let sprites = (sky.sprites.iter())
            .map(|placed| {
                let sprite = &state.sprites[placed.sprite];
                let (_, side, pixels) = image(sprite.image)?;
                let [x, y, z, w] = placed.rotation;

                let placement = match lights.get(&placed.sprite) {
                    Some(&light) => SkySpritePlacement::Light {
                        light_id: U32Id::from_u32(light),
                    },

                    None => SkySpritePlacement::Rotation {
                        rotation: Rotation::Quaternion {
                            value: TyQuaternionF64::from_xyzw(x, y, z, w),
                        },
                    },
                };

                Ok(SkySpriteRecord {
                    side,
                    pixels,
                    width: sprite.width,
                    placement,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(SkyRecord {
            face_width,
            faces,
            strength: sky.strength,
            sprites,
        })
    }
}

/// The side and pixels of the square PNG at `path`, read through `files`,
/// or why it isn't one.
fn read_square_png(files: &impl ReadFile, path: &Path) -> StdResult<(u32, Vec<TySrgbaU8>), String> {
    let bytes =
        ReadFile::read_file(files, path).map_err(|error| format!("failed to load: {error}"))?;
    let image = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
        .map_err(|error| format!("failed to load as a PNG: {error}"))?
        .into_rgba8();

    if image.width() != image.height() {
        return Err(format!(
            "is {} by {}, not square",
            image.width(),
            image.height()
        ));
    }

    let pixels = (image.pixels())
        .map(|&Rgba([red, green, blue, alpha])| TySrgbaU8::new(red, green, blue, alpha))
        .collect();

    Ok((image.width(), pixels))
}
