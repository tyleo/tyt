use crate::BoxOrder;

/// The fragment entries of a [`BoxDraw`](crate::BoxDraw)'s parts that draw
/// a box's hits at their own depth, each with the sorted boxes' part it
/// stands in for. Each entry takes two parts: its boxes with no mirror,
/// then those with one.
pub const HIT_PARTS: [(&str, usize); 4] = [
    ("held_hit", BoxOrder::HELD),
    ("inside_hit", BoxOrder::INSIDE),
    ("front_hit", BoxOrder::FRONT),
    ("crossed_hit", BoxOrder::CROSSED),
];
