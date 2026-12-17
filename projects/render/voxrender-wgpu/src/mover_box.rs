use crate::{BViewPage, BoxWords, PlacedBox};
use branded_id::UsizeId;

/// One box of a [`ViewMovers`](crate::ViewMovers) mover.
pub struct MoverBox {
    /// The box as built, and where it stands now.
    pub built: PlacedBox,
    pub now: PlacedBox,

    pub words: BoxWords,

    pub page: UsizeId<BViewPage>,

    /// Whether the box's fragments can cast a mirror ray.
    pub mirror: bool,

    /// Whether a solid box holds stray cells. Any other solid box is a slab.
    pub stray: bool,
}
