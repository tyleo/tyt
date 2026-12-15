use crate::{ReadFile, Result};
use branded_id::U32Id;
use sky_json::{
    SkyEntry,
    load::{LoadedSky, LoadedSkyBackground, load_sky_entry},
};
use ty_math::{TyQuaternionF64, TySrgbaU8};
use voxsmith::operations::object::{
    BRenderLight, BackgroundRecord, Rotation, SkyBackgroundRecord, SkyRecord, SkySpritePlacement,
    SkySpriteRecord,
};

/// The background under `sky` in voxsmith's shape, with the sky's file and
/// images read through `files`. Without a sky, white fills the pixels no ray
/// hits. A sky's sun follows the light `sun`, or keeps its rotation without
/// one. Errors as [`load_sky_entry`] does.
pub fn load_background_record(
    sky: Option<&SkyEntry>,
    sun: Option<U32Id<BRenderLight>>,
    files: &impl ReadFile,
) -> Result<BackgroundRecord> {
    let Some(sky) = sky else {
        return Ok(BackgroundRecord::Color(TySrgbaU8::new(255, 255, 255, 255)));
    };

    let loaded = load_sky_entry(sky, |path| ReadFile::read_file(files, path))?;

    Ok(BackgroundRecord::Sky(sky_record(loaded, sun)))
}

/// `sky` in voxsmith's shape, with its sun following the light `sun`.
fn sky_record(sky: LoadedSky, sun: Option<U32Id<BRenderLight>>) -> SkyRecord {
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
        sprites,
    }
}
