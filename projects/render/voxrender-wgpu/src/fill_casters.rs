/// Which of a scene's placements a [`LitFill`](crate::LitFill) lists as
/// those that can shadow a tile.
#[derive(Clone, Copy, PartialEq)]
pub enum FillCasters {
    /// Every placement.
    All,

    /// The placements that hold still.
    Still,

    /// The placements that move.
    Moving,
}
