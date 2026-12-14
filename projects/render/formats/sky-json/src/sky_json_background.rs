use crate::SkyJsonCube;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a sky draws under its sprites: an entry of
/// [`SkyJsonRuntimeState::backgrounds`](crate::SkyJsonRuntimeState::backgrounds).
#[derive(Clone, Copy, Debug, PartialEq)]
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
        /// The image, an index into
        /// [`SkyJsonRuntimeState::images`](crate::SkyJsonRuntimeState::images).
        image: usize,
    },
}
