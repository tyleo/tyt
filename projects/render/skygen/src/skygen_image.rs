/// An image of 8-bit sRGB pixels with straight alpha, row by row from the
/// top left.
#[derive(Clone, Debug, PartialEq)]
pub struct SkygenImage {
    /// The width in pixels.
    pub width: u32,

    /// The height in pixels.
    pub height: u32,

    /// The pixels as red, green, blue, and alpha.
    pub pixels: Vec<[u8; 4]>,
}
