use crate::load::LoadedSkySprite;

/// A sky of a `*.sky.json` with its images read.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedSky {
    /// Each face's side in pixels.
    pub face_width: u32,

    /// Each face's RGBA pixels in +X, -X, +Y, -Y, +Z, -Z order, rows top to
    /// bottom.
    pub faces: [Vec<[u8; 4]>; 6],

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// The sky's sprites, drawn in order over the cube.
    pub sprites: Vec<LoadedSkySprite>,
}
