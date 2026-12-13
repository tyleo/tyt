/// A placement of a [`TileScene`](crate::TileScene) that a
/// [`BoxView`](crate::BoxView) built from the scene can move, as
/// [`TileScene::mover`](crate::TileScene::mover) marks it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TileMover {
    /// The placement's place among the scene's movers.
    pub(crate) index: usize,
}
