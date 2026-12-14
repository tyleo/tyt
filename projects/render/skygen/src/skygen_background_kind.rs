/// The kind of background a generated sky draws under its sprites.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkygenBackgroundKind {
    /// A cube's six square faces, each the recipe's face width.
    Cube,

    /// One equirectangular image four faces wide and two tall. -Z lies at
    /// the image's middle, and its rows run from the zenith down.
    Equirect,
}
