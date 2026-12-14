use crate::{Error, Result};
use branded_id::U32Id;
use clap::Args;
use sky_json::load::{LoadedSkyBackground, load_sky};
use std::{fs, path::PathBuf};
use ty_math::{TyQuaternionF64, TySrgbaU8};
use voxrender::{RenderSky, RenderSkySprite, RenderSkySpritePlacement};

/// The baked sky a view draws its scene under.
#[derive(Args, Clone, Debug)]
pub struct SkyArgs {
    /// The `*.sky.json` that holds the sky.
    #[arg(value_name = "sky-json", long, requires = "sky_name")]
    pub sky: Option<PathBuf>,

    /// The name of the sky in `--sky`'s file.
    #[arg(value_name = "name", long, requires = "sky")]
    pub sky_name: Option<String>,

    /// A sprite of `--sky`'s file to place where the scene's sun shines
    /// from. The scene's first light is its sun. Without this, every sprite
    /// sits where the file puts it.
    #[arg(value_name = "sprite", long, requires = "sky")]
    pub sky_sun: Option<String>,
}

impl SkyArgs {
    /// The sky, or `None` without `--sky`. Errors if the file or its images
    /// fail to load, if the file has no `--sky-sun` sprite, or if
    /// [`RenderSky::new`] rejects the sky.
    pub fn sky(&self) -> Result<Option<RenderSky>> {
        let (Some(path), Some(name)) = (&self.sky, &self.sky_name) else {
            return Ok(None);
        };

        let follow = (self.sky_sun.iter())
            .map(|sprite| (sprite.clone(), 0))
            .collect();
        let sky = load_sky(path, name, &follow, |path| fs::read(path)).map_err(Error::Sky)?;

        let pixels = |pixels: Vec<[u8; 4]>| {
            (pixels.into_iter())
                .map(|[red, green, blue, alpha]| TySrgbaU8::new(red, green, blue, alpha))
                .collect::<Vec<_>>()
        };

        let sprites = (sky.sprites.into_iter())
            .map(|sprite| {
                let [x, y, z, w] = sprite.rotation;

                let placement = match sprite.light {
                    Some(light) => RenderSkySpritePlacement::Light {
                        light_id: U32Id::from_u32(light),
                    },

                    None => RenderSkySpritePlacement::Rotation {
                        rotation: TyQuaternionF64::from_xyzw(x, y, z, w),
                    },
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
        }
        .map_err(Error::Render)?;

        Ok(Some(sky))
    }
}
