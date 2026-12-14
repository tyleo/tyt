use crate::load::{LoadedSkyBackground, LoadedSkySprite};

/// A sky of a `*.sky.json` with its images read.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedSky {
    /// The cube or the equirectangular image.
    pub background: LoadedSkyBackground,

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// The sky's sprites, drawn in order over the background.
    pub sprites: Vec<LoadedSkySprite>,
}
