/// How a [`BoxView`](crate::BoxView) draws its scene.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewOptions {
    /// The most bytes of the scene's tiles a page holds. Without it, a page
    /// holds what one of the device's storage bindings does.
    pub page_bytes: Option<u64>,

    /// The fewest pixels one of an object's cells spans before a coarser
    /// copy's cells draw in its place. Zero draws every object's cells.
    pub detail: f64,

    /// The pixels a cell spans up to which the view keeps the cell's whole
    /// history while it moves. A history mixes each frame's pixels with
    /// what the frames before showed of the same points. Wider cells keep
    /// less of it. A still view keeps all of it. Without a count, the view
    /// keeps no history.
    pub history: Option<f64>,
}

impl ViewOptions {
    /// The pixels [`history`](Self::history) holds for a view that keeps
    /// a history and sets no count.
    pub const HISTORY_PIXELS: f64 = 6.0;
}
