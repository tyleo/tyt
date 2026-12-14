use crate::{SkygenBackgroundKind, SkygenPlacement, SkygenSprite};

/// A generated sky: a cube's faces or an equirectangular image, and the
/// sprites placed over it.
#[derive(Clone, Debug, PartialEq)]
pub struct SkygenSky {
    /// The kind of the sky's background.
    pub background_kind: SkygenBackgroundKind,

    /// The recipe's face width in pixels, which sets the background's size.
    pub face_width: u32,

    /// The opaque pixels, each image's rows top to bottom: a cube's faces
    /// in the order +X, -X, +Y, -Y, +Z, -Z, or the equirectangular image.
    pub pixels: Vec<[u8; 4]>,

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// The palette the pixels took their colors from.
    pub palette: Vec<[u8; 3]>,

    /// How many of the palette's colors the pixels use.
    pub colors_used: usize,

    /// Each sprite the sky places, once.
    pub sprites: Vec<SkygenSprite>,

    /// The placements, in drawing order.
    pub placements: Vec<SkygenPlacement>,
}
