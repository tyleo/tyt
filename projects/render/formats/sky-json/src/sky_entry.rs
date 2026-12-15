use crate::{SkyColor, SkyJsonBackground, SkyJsonSky};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where a renderer's sky comes from, as a profile's `sky` writes it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)
)]
pub enum SkyEntry {
    /// The sky `key` of the `*.sky.json` at `path`.
    File {
        /// The `*.sky.json`.
        path: PathBuf,

        /// The sky's key in the file.
        key: String,
    },

    /// A sky written in place, its image paths relative to the file holding
    /// it.
    Embedded {
        /// The sky.
        value: SkyJsonSky,
    },
}

impl SkyEntry {
    /// A sky of one `color` written in place, at full strength with no
    /// sprites.
    pub fn color(color: SkyColor) -> Self {
        SkyEntry::Embedded {
            value: SkyJsonSky {
                background: SkyJsonBackground::Color { color },
                strength: 1.0,
                sprites: Vec::new(),
            },
        }
    }

    /// The entry with each relative path it holds taken under `directory`:
    /// the file's path, or each image of a sky written in place.
    pub fn under(mut self, directory: &Path) -> Self {
        let place = |path: &mut PathBuf| *path = directory.join(&*path);

        match &mut self {
            SkyEntry::File { path, .. } => place(path),

            SkyEntry::Embedded { value } => {
                match &mut value.background {
                    SkyJsonBackground::Cube(cube) => cube.faces_mut().into_iter().for_each(place),
                    SkyJsonBackground::Equirect { image } => place(image),
                    SkyJsonBackground::Color { .. } => {}
                }

                for sprite in &mut value.sprites {
                    place(&mut sprite.image);
                }
            }
        }

        self
    }
}
