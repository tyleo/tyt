use crate::{SkyconfigJsonLight, SkyconfigJsonPalette, SkyconfigJsonSkySprite};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A sky a recipe can bake.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyconfigJsonSky {
    /// The faces' width in pixels, a power of two.
    pub face: u32,

    /// The index of the base in
    /// [`SkyconfigJsonRuntimeState::bases`](crate::SkyconfigJsonRuntimeState::bases).
    pub base: usize,

    /// The layers in drawing order, each an index into
    /// [`SkyconfigJsonRuntimeState::layers`](crate::SkyconfigJsonRuntimeState::layers).
    pub layers: Vec<usize>,

    /// Where the clouds take their light from.
    pub light: SkyconfigJsonLight,

    /// The sprites, drawn in order over the base and layers.
    pub sprites: Vec<SkyconfigJsonSkySprite>,

    /// The colors the sky's pixels take.
    pub palette: SkyconfigJsonPalette,

    /// How far each pixel dithers between its two nearest colors, from `0`
    /// to `1`.
    pub dither: f64,

    /// Whether a pixel whose color none of its four neighbors share takes
    /// their commonest.
    pub strays: bool,

    /// How much light the sky's pixels carry into reflections, `0` or more.
    pub strength: f64,
}
