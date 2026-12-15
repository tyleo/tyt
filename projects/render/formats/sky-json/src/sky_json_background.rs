use crate::{SkyColor, SkyJsonCube};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What a [`SkyJsonSky`](crate::SkyJsonSky) draws under its sprites.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)
)]
pub enum SkyJsonBackground {
    /// A cube's six faces.
    Cube(SkyJsonCube),

    /// One equirectangular image: opaque, twice as wide as it is tall, and a
    /// power of two wide. -Z lies at its middle and the zenith along its top
    /// row.
    Equirect {
        /// The PNG.
        image: PathBuf,
    },

    /// One color in every direction.
    Color {
        /// The color. An image keeps its alpha where no ray hits.
        color: SkyColor,
    },
}
