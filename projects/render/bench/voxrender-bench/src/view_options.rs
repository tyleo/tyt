/// How a [`BoxView`](crate::BoxView) draws its scene.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewOptions {
    /// The most bytes of the scene's tiles a page holds. Without it, a page
    /// holds what one of the device's storage bindings does.
    pub page_bytes: Option<u64>,

    /// The fewest pixels one of an object's cells spans before a coarser
    /// copy's cells draw in its place. Zero draws every object's cells.
    pub detail: f64,

    /// Whether the view keeps a history, which mixes each frame's pixels
    /// with what the frames before showed of the same points.
    pub history: bool,
}
