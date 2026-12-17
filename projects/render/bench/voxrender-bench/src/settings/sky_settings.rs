use crate::{Error, Result, sky_usage};
use branded_id::U32Id;
use sky_json::{
    SkyEntry,
    load::{LoadedSkyBackground, load_sky_entry},
};
use std::{fs, path::Path};
use ty_math::{TyQuaternionF64, TySrgbU8, TySrgbaU8};
use voxrender::{RenderReflections, RenderSky, RenderSkySprite, RenderSkySpritePlacement};

/// The sky a view draws its scene under, or the plain backdrop without one,
/// and what the reflections read.
#[derive(Clone, Debug, PartialEq)]
pub struct SkySettings {
    /// The sky, or `None` for the plain backdrop.
    pub sky: Option<SkyEntry>,

    /// What the reflections read.
    pub reflections: RenderReflections,
}

impl SkySettings {
    /// The settings of `sky`, with `reflections` defaulting to the sky where
    /// there is one, else the hemisphere lights. Errors on reflections of the
    /// sky without a sky.
    pub fn new(sky: Option<SkyEntry>, reflections: Option<RenderReflections>) -> Result<Self> {
        if sky.is_none() && reflections == Some(RenderReflections::Sky) {
            return Err(sky_usage(
                "the reflections read the sky, and the run sets no sky; give a sky or \
                 --reflections hemisphere"
                    .to_owned(),
            ));
        }

        let reflections = reflections.unwrap_or(match sky {
            Some(_) => RenderReflections::Sky,
            None => RenderReflections::Hemisphere,
        });

        Ok(SkySettings { sky, reflections })
    }

    /// The sky, with its relative paths under `directory`, or `None` for the
    /// plain backdrop. Errors on a sky color that is not opaque.
    pub fn render_sky(&self, directory: &Path) -> Result<Option<RenderSky>> {
        let Some(entry) = &self.sky else {
            return Ok(None);
        };

        let sky = load_sky_entry(&entry.clone().under(directory), |path| fs::read(path))
            .map_err(Error::Sky)?;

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

        let reflections = self.reflections;

        let sky = match sky.background {
            LoadedSkyBackground::Cube { face_width, faces } => RenderSky::new(
                face_width,
                faces.map(pixels),
                sky.strength,
                reflections,
                sprites,
            ),

            LoadedSkyBackground::Equirect {
                width,
                pixels: image,
            } => RenderSky::equirect(width, pixels(image), sky.strength, reflections, sprites),

            LoadedSkyBackground::Color {
                color: [red, green, blue, alpha],
            } => {
                if alpha != u8::MAX {
                    return Err(sky_usage(format!(
                        "the sky's color has alpha {alpha}, and the bench draws opaque skies"
                    )));
                }

                RenderSky::color(
                    TySrgbU8::new(red, green, blue),
                    sky.strength,
                    reflections,
                    sprites,
                )
            }
        }
        .map_err(Error::Render)?;

        Ok(Some(sky))
    }
}

#[cfg(test)]
mod tests {
    use crate::settings::SkySettings;
    use voxrender::RenderReflections;

    #[test]
    fn reflections_of_the_sky_without_a_sky_error() {
        let error = SkySettings::new(None, Some(RenderReflections::Sky))
            .unwrap_err()
            .to_string();

        assert!(
            error.contains(
                "the reflections read the sky, and the run sets no sky; give a sky or \
                 --reflections hemisphere"
            ),
            "{error}"
        );
    }
}
