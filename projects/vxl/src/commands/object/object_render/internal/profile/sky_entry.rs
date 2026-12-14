use crate::{ReadFile, Result};
use branded_id::U32Id;
use serde::Deserialize;
use sky_json::load::{LoadedSkyBackground, load_sky};
use std::{collections::BTreeMap, path::PathBuf};
use ty_math::{TyQuaternionF64, TySrgbaU8};
use voxsmith::operations::object::{
    Rotation, SkyBackgroundRecord, SkyRecord, SkySpritePlacement, SkySpriteRecord,
};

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
    /// `files`. Errors as [`load_sky`] does.
    pub(crate) fn into_record(self, files: &impl ReadFile) -> Result<SkyRecord> {
        let sky = load_sky(&self.path, &self.sky, &self.follow, |path| {
            ReadFile::read_file(files, path)
        })?;

        let pixels = |pixels: Vec<[u8; 4]>| {
            (pixels.into_iter())
                .map(|[red, green, blue, alpha]| TySrgbaU8::new(red, green, blue, alpha))
                .collect::<Vec<_>>()
        };

        let sprites = (sky.sprites.into_iter())
            .map(|sprite| {
                let [x, y, z, w] = sprite.rotation;

                let placement = match sprite.light {
                    Some(light) => SkySpritePlacement::Light {
                        light_id: U32Id::from_u32(light),
                    },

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
        };

        Ok(SkyRecord {
            background,
            strength: sky.strength,
            sprites,
        })
    }
}
