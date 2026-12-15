use crate::{Error, Result};
use branded_id::U32Id;
use clap::{ArgAction, Args};
use sky_json::{
    SkyColor, SkyEntry, choose_sky,
    load::{LoadedSkyBackground, load_sky_entry},
};
use std::{
    fs,
    io::{Error as IOError, ErrorKind},
    path::{Path, PathBuf},
    result::Result as StdResult,
};
use ty_math::{TyQuaternionF64, TySrgbU8, TySrgbaU8};
use voxrender::{RenderSky, RenderSkySprite, RenderSkySpritePlacement};

/// The sky a view draws its scene under, or the plain backdrop without one.
#[derive(Args, Clone, Debug)]
pub struct SkyArgs {
    /// The sky in the JSON a profile's `sky` takes: a sky of a file,
    /// `{"kind": "file", "path": ..., "key": ...}`, or one written in place,
    /// `{"kind": "embedded", "value": ...}`. The sky's sun follows the
    /// scene's first light.
    #[arg(
        value_name = "sky",
        long,
        value_parser = parse_sky,
        conflicts_with_all = ["sky_file", "sky_key", "sky_background", "no_sky"]
    )]
    pub sky: Option<SkyEntry>,

    /// The `*.sky.json` holding the sky `--sky-key` picks.
    #[arg(value_name = "sky-file", long)]
    pub sky_file: Option<PathBuf>,

    /// The key of the sky in `--sky-file`.
    #[arg(value_name = "sky-key", long)]
    pub sky_key: Option<String>,

    /// A sky of one opaque color written in place, as `#RRGGBB`.
    #[arg(
        value_name = "sky-background",
        long,
        conflicts_with_all = ["sky_file", "sky_key", "no_sky"]
    )]
    pub sky_background: Option<SkyColor>,

    /// The plain backdrop, in place of a profile's sky.
    #[arg(
        value_name = "no-sky",
        long,
        default_value_t = false,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true",
        conflicts_with_all = ["sky_file", "sky_key"]
    )]
    pub no_sky: bool,
}

impl SkyArgs {
    /// The sky, with its relative paths under `directory`, or `None` for the
    /// plain backdrop. Errors as [`choose_sky`] and [`load_sky_entry`] do,
    /// if the sky's color is not opaque, or if [`RenderSky`] rejects the
    /// sky.
    pub fn sky(&self, directory: &Path) -> Result<Option<RenderSky>> {
        let usage = |message: String| Error::Sky(IOError::new(ErrorKind::InvalidInput, message));

        let Some(entry) = choose_sky(
            self.sky.clone(),
            self.sky_file.clone(),
            self.sky_key.clone(),
            self.sky_background,
            self.no_sky,
        )
        .map_err(usage)?
        else {
            return Ok(None);
        };

        let sky =
            load_sky_entry(&entry.under(directory), |path| fs::read(path)).map_err(Error::Sky)?;

        let pixels = |pixels: Vec<[u8; 4]>| {
            (pixels.into_iter())
                .map(|[red, green, blue, alpha]| TySrgbaU8::new(red, green, blue, alpha))
                .collect::<Vec<_>>()
        };

        let sprites = (sky.sprites.into_iter())
            .map(|sprite| {
                let [x, y, z, w] = sprite.rotation;

                let placement = if sprite.sun {
                    RenderSkySpritePlacement::Light {
                        light_id: U32Id::from_u32(0),
                    }
                } else {
                    RenderSkySpritePlacement::Rotation {
                        rotation: TyQuaternionF64::from_xyzw(x, y, z, w),
                    }
                };

                RenderSkySprite {
                    side: sprite.side,
                    pixels: pixels(sprite.pixels),
                    width: sprite.width.to_radians(),
                    placement,
                }
            })
            .collect();

        let sky = match sky.background {
            LoadedSkyBackground::Cube { face_width, faces } => {
                RenderSky::new(face_width, faces.map(pixels), sky.strength, sprites)
            }

            LoadedSkyBackground::Equirect {
                width,
                pixels: image,
            } => RenderSky::equirect(width, pixels(image), sky.strength, sprites),

            LoadedSkyBackground::Color {
                color: [red, green, blue, alpha],
            } => {
                if alpha != u8::MAX {
                    return Err(usage(format!(
                        "the sky's color has alpha {alpha}, and the bench draws opaque skies"
                    )));
                }

                RenderSky::color(TySrgbU8::new(red, green, blue), sky.strength, sprites)
            }
        }
        .map_err(Error::Render)?;

        Ok(Some(sky))
    }
}

/// The sky entry `text` writes as JSON, for `--sky`.
fn parse_sky(text: &str) -> StdResult<SkyEntry, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}
