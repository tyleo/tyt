#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sprite a sky lays over its faces: an entry of
/// [`SkyconfigJsonRuntimeState::sprites`](crate::SkyconfigJsonRuntimeState::sprites).
/// `kind` selects what paints it. Its pixels are as wide on the sky as the
/// faces' pixels at the middle of a face.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SkyconfigJsonSprite {
    /// A sun: rings of three colors, from the core out, as `#RRGGBB`.
    Disc {
        /// The pixels across.
        side: u32,

        /// The core, middle, and rim colors.
        colors: [String; 3],
    },

    /// A moon lit from its right, its dark side clear.
    Moon {
        /// The pixels across.
        side: u32,

        /// The lit face, seas, and rim colors, as `#RRGGBB`.
        colors: [String; 3],

        /// How far the moon has waned: `0` is full, `0.5` is half, and the
        /// value stays below `1`.
        phase: f64,
    },

    /// Hand-drawn pixels.
    Image {
        /// The square PNG, relative to the document.
        path: String,
    },
}
