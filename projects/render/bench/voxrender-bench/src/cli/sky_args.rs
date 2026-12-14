use crate::{Error, Result};
use clap::Args;
use sky_json::load::load_sky;
use std::{collections::BTreeMap, fs, path::PathBuf};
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
}

impl SkyArgs {
    /// The sky with each sprite's rotation from the file, or `None` without
    /// `--sky`. Errors if the file or its images fail to load, or if
    /// [`RenderSky::new`] rejects the sky.
    pub fn sky(&self) -> Result<Option<(RenderSky, Vec<TyQuaternionF64>)>> {
        let (Some(path), Some(name)) = (&self.sky, &self.sky_name) else {
            return Ok(None);
        };

        let sky =
            load_sky(path, name, &BTreeMap::new(), |path| fs::read(path)).map_err(Error::Sky)?;

        let pixels = |pixels: Vec<[u8; 4]>| {
            (pixels.into_iter())
                .map(|[red, green, blue, alpha]| TySrgbaU8::new(red, green, blue, alpha))
                .collect::<Vec<_>>()
        };

        let rotations: Vec<_> = (sky.sprites.iter())
            .map(|sprite| {
                let [x, y, z, w] = sprite.rotation;

                TyQuaternionF64::from_xyzw(x, y, z, w)
            })
            .collect();

        let sprites = (sky.sprites.into_iter().zip(&rotations))
            .map(|(sprite, &rotation)| RenderSkySprite {
                side: sprite.side,
                pixels: pixels(sprite.pixels),
                width: sprite.width.to_radians(),
                placement: RenderSkySpritePlacement::Rotation { rotation },
            })
            .collect();

        let sky = RenderSky::new(sky.face_width, sky.faces.map(pixels), sky.strength, sprites)
            .map_err(Error::Render)?;

        Ok(Some((sky, rotations)))
    }
}
