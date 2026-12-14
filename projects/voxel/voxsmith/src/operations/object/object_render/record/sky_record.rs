use crate::operations::object::SkySpriteRecord;
use ty_math::TySrgbaU8;

/// A render run's sky: a cube's six faces and the sprites drawn over them.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyRecord {
    /// Each face's side in pixels.
    pub face_width: u32,

    /// Each face's pixels, in voxrender's `SkyFace::ALL` order, rows top to
    /// bottom.
    pub faces: [Vec<TySrgbaU8>; 6],

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// The sprites, drawn in order over the cube.
    pub sprites: Vec<SkySpriteRecord>,
}
