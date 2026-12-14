use crate::operations::object::SkySpritePlacement;
use ty_math::TySrgbaU8;

/// One sprite of a render run's sky: a square image laid on the sky in its
/// own grid.
#[derive(Clone, Debug, PartialEq)]
pub struct SkySpriteRecord {
    /// The image's side in pixels.
    pub side: u32,

    /// The image's pixels, rows top to bottom.
    pub pixels: Vec<TySrgbaU8>,

    /// The angle across the sprite in degrees, below `180`.
    pub width: f64,

    /// Where the sprite sits.
    pub placement: SkySpritePlacement,
}
