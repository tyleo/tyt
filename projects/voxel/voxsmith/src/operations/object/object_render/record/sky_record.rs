use crate::operations::object::SkySpriteRecord;
use ty_math::TySrgbaU8;

/// A render run's sky: the image of a cube's faces in the cross layout,
/// with its sprites in the cross's spare squares.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyRecord {
    /// The image width in pixels.
    pub width: u32,

    /// The image height in pixels.
    pub height: u32,

    /// The image's pixels, rows top to bottom and pixels left to right
    /// within a row.
    pub pixels: Vec<TySrgbaU8>,

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// The sprites, drawn in order over the cube.
    pub sprites: Vec<SkySpriteRecord>,
}
