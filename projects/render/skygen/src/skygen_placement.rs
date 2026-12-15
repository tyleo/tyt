/// A sprite placed on a generated sky.
#[derive(Clone, Debug, PartialEq)]
pub struct SkygenPlacement {
    /// The sprite's index in [`SkygenSky::sprites`](crate::SkygenSky::sprites).
    pub sprite: usize,

    /// The quaternion `[x, y, z, w]` that turns +Z to the sprite's center
    /// and +Y to its up.
    pub rotation: [f64; 4],

    /// Whether the sprite is the sky's sun.
    pub sun: bool,
}
