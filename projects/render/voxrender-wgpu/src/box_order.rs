use crate::{BViewBox, BoxRun, BoxWords, EyeField, LISTS, SightCover};
use branded_id::UsizeId;

/// The part of a detail by which two frames' reads of it differ at most
/// while the detail holds. A frame works its detail out from its eyes.
const PICKED: f32 = 0.001;

/// The order one sort gives a view's boxes, nearest first to where a head
/// stood. A marched box within the order's cover of that place counts as
/// near because an eye can enter it. A near box draws its back faces. A
/// near box that crosses another placement's box draws back faces for an
/// eye it holds and front faces for one it does not. A solid box draws its
/// front faces because a ray that starts inside one sees none of it.
#[derive(Default)]
pub struct BoxOrder {
    /// Where the head stood.
    pub from: [f32; 3],

    /// How far from there the cover reaches.
    pub covered: f32,

    /// What the sort picked the boxes that draw under, as
    /// [`BoxLists::sort`](crate::BoxLists::sort) took it.
    pub finest: f32,

    /// The directions the order's boxes cover from where the head stood.
    pub sight: SightCover,

    /// The boxes in draw order with their runs, as a view draws them that
    /// hides none. Each opaque part's boxes come a page at a time, nearest
    /// first within a page. The glass follows, farthest first: every box
    /// through its front faces, then the boxes an eye can stand in through
    /// their back faces.
    pub words: Vec<BoxWords>,
    pub runs: Vec<BoxRun>,

    /// The place in its list of each opaque box of `words`.
    pub boxes: Vec<UsizeId<BViewBox>>,

    /// The glowing boxes in the halo's draw order with their runs, for a
    /// scene that blooms.
    pub glow: Vec<BoxWords>,
    pub glow_runs: Vec<BoxRun>,

    /// Room a sort works in.
    pub shown: [Vec<UsizeId<BViewBox>>; LISTS],
    pub parts: [Vec<UsizeId<BViewBox>>; Self::PARTS],
    pub solid_keys: Vec<u64>,
    pub marched_keys: Vec<u64>,
    pub glass_keys: Vec<u64>,
    pub spare_keys: Vec<u64>,
    pub spare_boxes: Vec<UsizeId<BViewBox>>,
}

impl BoxOrder {
    /// Where each kind of opaque box starts among a view's parts, and how
    /// many opaque parts there are. Held and inside boxes take a part each.
    /// Each other kind takes two: its boxes with no mirror, then those with
    /// one.
    ///
    /// A box of stray cells juts from its tile's marched box. The stray
    /// boxes draw ahead of the marched ones, whose fragments they hide. The
    /// slabs draw after them because a march's hit hides more slabs than a
    /// slab hides marches.
    pub const HELD: usize = 0;
    pub const INSIDE: usize = 1;
    pub const STRAY: usize = 2;
    pub const FRONT: usize = 4;
    pub const SLAB: usize = 6;
    pub const CROSSED: usize = 8;
    pub const PARTS: usize = 10;

    /// Whether the order holds for a head at `head` whose eyes can enter
    /// the boxes within `reach` of it and see `fields`: each such box lies
    /// within the cover, and each field within the sight.
    pub fn holds(&self, head: [f32; 3], reach: f32, fields: &[EyeField; 2]) -> bool {
        self.moved(head) + reach <= self.covered && self.sight.left(fields) >= 0.0
    }

    /// Whether a view should have the next order under way.
    ///
    /// # Arguments
    ///
    /// 1. `head`: where the head stands
    /// 2. `reach`: how far from the head a box can hold an eye
    /// 3. `slack`: how far past `reach` an order made for a head at rest
    ///    covers
    /// 4. `pace`: how far the head goes before an order asked for now can
    ///    land. The order is spent where a head that much further on has
    ///    left the cover. It is also spent where the cover reaches over
    ///    twice as far as `slack` and `pace` ask, as after a head slows
    pub fn spent(&self, head: [f32; 3], reach: f32, slack: f32, pace: f32) -> bool {
        self.moved(head) + reach + pace > self.covered
            || self.covered - reach > 2.0 * (slack + pace)
    }

    /// Whether the sort picked the boxes that draw under `finest`, to
    /// within the rounding of a frame's eyes.
    pub fn picked_under(&self, finest: f32) -> bool {
        (self.finest - finest).abs() <= PICKED * self.finest.max(finest)
    }

    /// How far `head` lies from where the order's head stood.
    fn moved(&self, head: [f32; 3]) -> f32 {
        let square: f32 = (0..3)
            .map(|axis| (head[axis] - self.from[axis]).powi(2))
            .sum();

        square.sqrt()
    }
}

#[cfg(test)]
mod tests {
    use crate::{BoxOrder, SightCover, row_fields};

    /// An order from the origin that covers 1.5 m.
    fn order() -> BoxOrder {
        BoxOrder {
            covered: 1.5,
            ..BoxOrder::default()
        }
    }

    #[test]
    fn an_order_holds_while_the_heads_reach_stays_in_its_cover() {
        let fields = row_fields(0.0);

        assert!(order().holds([1.0, 0.0, 0.0], 0.5, &fields));
        assert!(!order().holds([1.0, 0.0, 0.1], 0.5, &fields));
        assert!(!order().holds([0.0, 0.0, 0.0], 1.6, &fields));
    }

    #[test]
    fn an_order_holds_while_the_eyes_fields_stay_in_its_sight() {
        let order = BoxOrder {
            sight: SightCover::new(&row_fields(0.0), 10.0),
            ..order()
        };

        assert!(order.holds([0.0; 3], 0.5, &row_fields(9.0)));
        assert!(!order.holds([0.0; 3], 0.5, &row_fields(11.0)));
    }

    #[test]
    fn an_order_is_spent_once_the_heads_pace_leaves_its_cover() {
        // The head stands 0.5 m out with 0.5 m of reach, so 0.5 m of cover
        // is left.
        assert!(!order().spent([0.5, 0.0, 0.0], 0.5, 1.0, 0.5));
        assert!(order().spent([0.5, 0.0, 0.0], 0.5, 1.0, 0.6));

        // An order that no longer holds is spent at any pace.
        assert!(order().spent([2.0, 0.0, 0.0], 0.5, 1.0, 0.0));
    }

    #[test]
    fn an_order_was_picked_under_a_detail_a_rounding_off_its_own() {
        let order = BoxOrder {
            finest: 0.002,
            ..BoxOrder::default()
        };

        assert!(order.picked_under(0.002));
        assert!(order.picked_under(0.002_001));
        assert!(!order.picked_under(0.002_1));
        assert!(!order.picked_under(0.0));

        // An order picked with no coarser copy holds for no detail alone.
        assert!(BoxOrder::default().picked_under(0.0));
        assert!(!BoxOrder::default().picked_under(0.002));
    }

    #[test]
    fn an_order_is_spent_where_it_covers_over_twice_the_heads_need() {
        // The cover reaches 1 m past the reach.
        assert!(!order().spent([0.0; 3], 0.5, 0.5, 0.0));
        assert!(order().spent([0.0; 3], 0.5, 0.4, 0.0));
        assert!(!order().spent([0.0; 3], 0.5, 0.4, 0.2));
    }
}
