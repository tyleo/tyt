use crate::{BObjectTile, BTilePlacement};
use branded_id::UsizeId;

/// A tile whose corners a point or spot light's fill casts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LampTile {
    /// The light's place among the view's lamps.
    pub lamp: usize,

    /// The tile's placement.
    pub placement: UsizeId<BTilePlacement>,

    /// The tile among its object's mask tiles.
    pub tile: UsizeId<BObjectTile>,

    /// The word of the tile's first record cell's corners in its page's lit
    /// words.
    pub first: u32,
}
