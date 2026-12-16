use crate::{BObjectTile, BTilePlacement};
use branded_id::UsizeId;

/// A tile whose face corners a [`LampBake`](crate::LampBake) bakes.
#[derive(Clone, Debug, PartialEq)]
pub struct LampBakeTile {
    /// The tile's placement.
    pub placement: UsizeId<BTilePlacement>,

    /// The tile among its object's mask tiles.
    pub tile: UsizeId<BObjectTile>,

    /// The first of the tile's baked words in its page's lit words.
    pub first: u32,

    /// Each baked lamp that reaches the tile: its place among the view's
    /// lamps, then the first word of its corners for the tile, or
    /// [`LampLayout::NO_CORNERS`](crate::LampLayout::NO_CORNERS) for a lamp
    /// that casts no shadow.
    pub lamps: Vec<(usize, u32)>,
}
