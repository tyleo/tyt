use ty_math::TySrgbaU8;

/// The pixels a [`SkyRecord`](crate::operations::object::SkyRecord) draws
/// under its sprites, each image's rows top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub enum SkyBackgroundRecord {
    /// A cube's six square faces.
    Cube {
        /// Each face's side in pixels.
        face_width: u32,

        /// Each face's pixels, in voxrender's `SkyFace::ALL` order.
        faces: [Vec<TySrgbaU8>; 6],
    },

    /// One equirectangular image, twice as wide as it is tall.
    Equirect {
        /// The image's width in pixels.
        width: u32,

        /// The image's pixels.
        pixels: Vec<TySrgbaU8>,
    },

    /// One color in every direction. The image keeps its alpha where no ray
    /// hits.
    Color(TySrgbaU8),
}
