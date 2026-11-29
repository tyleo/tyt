/// What a wearer asks of one frame of a
/// [`ModelGallery`](crate::ModelGallery). A speed of 1 is the gallery's
/// full speed, and a negative speed runs the other way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GalleryControls {
    /// The models to step by: 1 for the next, -1 for the one before.
    pub step: i32,

    /// Whether to switch the model between the table and life size.
    pub resize: bool,

    /// Whether to set the model back on the table as it landed.
    pub reset: bool,

    /// How fast to move along the tracking space's +X and its -Z, which
    /// is ahead.
    pub walk: [f32; 2],

    /// How fast to rise along the tracking space's +Y.
    pub rise: f32,

    /// How fast to turn the tracking space to the right about its +Y.
    pub turn: f32,

    /// How fast to tip the tracking space up about the level line to the
    /// wearer's right.
    pub tip: f32,

    /// How fast the model grows. A negative speed shrinks it.
    pub grow: f32,

    /// The meters ahead of the head to the point a growing model holds
    /// still around.
    pub held: f32,
}
