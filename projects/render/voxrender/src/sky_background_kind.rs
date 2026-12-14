/// The kind of background a sky draws under its sprites.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SkyBackgroundKind {
    /// A cube's six square faces, read by [`SkyTexel`](crate::SkyTexel).
    Cube,

    /// One image twice as wide as it is tall, read by
    /// [`EquirectTexel`](crate::EquirectTexel).
    Equirect,
}
