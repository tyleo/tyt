/// The pixels a [`LoadedSky`](crate::load::LoadedSky) draws under its
/// sprites, each image's rows top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadedSkyBackground {
    /// A cube's six square faces.
    Cube {
        /// Each face's side in pixels.
        face_width: u32,

        /// Each face's RGBA pixels in +X, -X, +Y, -Y, +Z, -Z order.
        faces: [Vec<[u8; 4]>; 6],
    },

    /// One equirectangular image, twice as wide as it is tall.
    Equirect {
        /// The image's width in pixels.
        width: u32,

        /// The image's RGBA pixels.
        pixels: Vec<[u8; 4]>,
    },

    /// One color in every direction.
    Color {
        /// The RGBA channels. An image keeps the alpha where no ray hits.
        color: [u8; 4],
    },
}
