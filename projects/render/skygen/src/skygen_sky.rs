use crate::{SkygenPlacement, SkygenSprite};

/// A generated sky: a cube's faces and the sprites placed over them.
#[derive(Clone, Debug, PartialEq)]
pub struct SkygenSky {
    /// The faces' width in pixels.
    pub face_width: u32,

    /// The faces' opaque pixels, `face_width` squared each, in the order
    /// +X, -X, +Y, -Y, +Z, -Z.
    pub faces: [Vec<[u8; 4]>; 6],

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// The palette the faces' pixels took their colors from.
    pub palette: Vec<[u8; 3]>,

    /// How many of the palette's colors the faces use.
    pub colors_used: usize,

    /// Each sprite the sky places, once.
    pub sprites: Vec<SkygenSprite>,

    /// The placements, in drawing order.
    pub placements: Vec<SkygenPlacement>,
}
