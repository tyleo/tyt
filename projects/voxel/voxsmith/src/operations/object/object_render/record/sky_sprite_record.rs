use crate::operations::object::SkySpritePlacement;

/// One sprite of a render run's sky: a square of the sky's image laid on
/// the sky in its own grid.
#[derive(Clone, Debug, PartialEq)]
pub struct SkySpriteRecord {
    /// The column of the square's top left pixel.
    pub x: u32,

    /// The row of the square's top left pixel.
    pub y: u32,

    /// The square's side in pixels.
    pub side: u32,

    /// The angle across the sprite in degrees, below `180`.
    pub width: f64,

    /// Where the sprite sits.
    pub placement: SkySpritePlacement,
}
