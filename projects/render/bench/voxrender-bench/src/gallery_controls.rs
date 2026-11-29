/// What a wearer asks of one frame of a
/// [`ModelGallery`](crate::ModelGallery). A speed of 1 is the gallery's
/// full speed, and a negative speed runs the other way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GalleryControls {
    /// The models to step by: 1 for the next, -1 for the one before.
    pub step: i32,

    /// Whether to switch the model between the table and life size.
    pub resize: bool,

    /// How fast to walk to the head's right and ahead of it along the
    /// floor.
    pub walk: [f32; 2],

    /// How far the turn stick leans to the right, from -1 to 1.
    pub turn: f32,

    /// How fast to rise.
    pub rise: f32,

    /// How fast the model grows. A negative speed shrinks it.
    pub grow: f32,

    /// The meters ahead of the head to the point a growing model holds
    /// still around.
    pub held: f32,
}
