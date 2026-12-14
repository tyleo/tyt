/// A sprite a [`LoadedSky`](crate::load::LoadedSky) places, with its image
/// read.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedSkySprite {
    /// The image's side in pixels.
    pub side: u32,

    /// The image's RGBA pixels, rows top to bottom, with straight alpha.
    pub pixels: Vec<[u8; 4]>,

    /// The angle across the sprite in degrees.
    pub width: f64,

    /// The sprite's rotation as `[x, y, z, w]`.
    pub rotation: [f64; 4],

    /// The light the sprite follows in place of its rotation, from
    /// [`load_sky`](crate::load::load_sky)'s `follow`. `None` keeps the
    /// rotation.
    pub light: Option<u32>,
}
