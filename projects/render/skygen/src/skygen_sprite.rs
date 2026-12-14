use crate::SkygenImage;

/// A sprite a generated sky places.
#[derive(Clone, Debug, PartialEq)]
pub struct SkygenSprite {
    /// The sprite's index in the recipe's sprites.
    pub sprite: usize,

    /// The square image.
    pub image: SkygenImage,

    /// The angle across the sprite in degrees. It makes the sprite's pixels
    /// as wide as the faces' pixels at the middle of a face.
    pub width: f64,
}
