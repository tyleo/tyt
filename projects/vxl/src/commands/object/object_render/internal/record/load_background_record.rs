use crate::{Error, ReadFile, Result};
use branded_id::U32Id;
use sky_json::{
    SkyEntry,
    load::{LoadedSky, LoadedSkyBackground, load_sky_entry},
};
use ty_math::{TyQuaternionF64, TySrgbaU8};
use voxsmith::operations::object::{
    BRenderLight, BackgroundRecord, RenderReflections, Rotation, SkyBackgroundRecord, SkyRecord,
    SkySpritePlacement, SkySpriteRecord,
};

/// The background under `sky` in voxsmith's shape, with the sky's file and
/// images read through `files`. Without a sky, white fills the pixels no ray
/// hits. The reflections read `reflections`, else the sky where there is
/// one. A sky's sun follows the light `sun`, or keeps its rotation without
/// one. Errors on reflections of the sky without a sky, and as
/// [`load_sky_entry`] does.
pub fn load_background_record(
    sky: Option<&SkyEntry>,
    reflections: Option<RenderReflections>,
    sun: Option<U32Id<BRenderLight>>,
    files: &impl ReadFile,
) -> Result<BackgroundRecord> {
    let Some(sky) = sky else {
        if reflections == Some(RenderReflections::Sky) {
            return Err(Error::usage(
                "the reflections read the sky, and the run sets no sky; give a sky or \
                 --reflections hemisphere",
            ));
        }

        return Ok(BackgroundRecord::Color(TySrgbaU8::new(255, 255, 255, 255)));
    };

    let loaded = load_sky_entry(sky, |path| ReadFile::read_file(files, path))?;

    Ok(BackgroundRecord::Sky(sky_record(
        loaded,
        reflections.unwrap_or(RenderReflections::Sky),
        sun,
    )))
}

/// `sky` in voxsmith's shape.
fn sky_record(
    sky: LoadedSky,
    reflections: RenderReflections,
    sun: Option<U32Id<BRenderLight>>,
) -> SkyRecord {
    let pixels = |pixels: Vec<[u8; 4]>| {
        (pixels.into_iter())
            .map(|[red, green, blue, alpha]| TySrgbaU8::new(red, green, blue, alpha))
            .collect::<Vec<_>>()
    };

    let sprites = (sky.sprites.into_iter())
        .map(|sprite| {
            let [x, y, z, w] = sprite.rotation;

            let placement = match sun.filter(|_| sprite.sun) {
                Some(light_id) => SkySpritePlacement::Light { light_id },

                None => SkySpritePlacement::Rotation {
                    rotation: Rotation::Quaternion {
                        value: TyQuaternionF64::from_xyzw(x, y, z, w),
                    },
                },
            };

            SkySpriteRecord {
                side: sprite.side,
                pixels: pixels(sprite.pixels),
                width: sprite.width,
                placement,
            }
        })
        .collect();

    let background = match sky.background {
        LoadedSkyBackground::Cube { face_width, faces } => SkyBackgroundRecord::Cube {
            face_width,
            faces: faces.map(pixels),
        },

        LoadedSkyBackground::Equirect {
            width,
            pixels: image,
        } => SkyBackgroundRecord::Equirect {
            width,
            pixels: pixels(image),
        },

        LoadedSkyBackground::Color {
            color: [red, green, blue, alpha],
        } => SkyBackgroundRecord::Color(TySrgbaU8::new(red, green, blue, alpha)),
    };

    SkyRecord {
        background,
        strength: sky.strength,
        reflections,
        sprites,
    }
}
