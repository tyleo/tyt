use crate::{BoxLists, BoxOrder};
use std::{
    mem,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread::Builder,
};

/// The frames of a head's pace that a sort asked for ahead of need covers
/// past the slack. Such a sort lands a frame or two after its ask.
const AHEAD: f32 = 4.0;

/// Why a channel to the sorting thread never closes under a sorter.
const RUNS: &str = "the sorting thread runs while its sorter lives";

/// Keeps a view's boxes sorted for a head that moves. A thread of the
/// sorter's makes each sort. [`follow`](Self::follow) asks for the next
/// sort before the head needs it and takes its order once it lands.
///
/// A frame waits on a sort only where the head leaves its order's cover
/// before the next order lands: on the first frame, after a jump, and as a
/// fast flight starts.
pub struct BoxSorter {
    asks: Sender<Ask>,

    orders: Receiver<BoxOrder>,

    /// The order the boxes draw in, once a sort has landed.
    order: Option<BoxOrder>,

    /// An order no longer drawn, kept for its room.
    spare: BoxOrder,

    /// Whether a sort is under way.
    asked: bool,

    /// Where the head stood at the last [`follow`](Self::follow).
    head: Option<[f32; 3]>,
}

/// A sort for the thread to make, as [`BoxLists::sort`] takes it.
struct Ask {
    head: [f32; 3],

    covered: f32,

    finest: f32,

    order: BoxOrder,
}

impl BoxSorter {
    /// Starts the thread that sorts `lists`. The thread ends once the
    /// sorter drops.
    pub fn new(lists: Arc<BoxLists>) -> Self {
        let (asks, asked) = mpsc::channel();
        let (sorted, orders) = mpsc::channel();

        // A profile lists the thread under its name.
        Builder::new()
            .name("box sorter".to_owned())
            .spawn(move || {
                for ask in asked {
                    let Ask {
                        head,
                        covered,
                        finest,
                        mut order,
                    } = ask;

                    lists.sort(head, covered, finest, &mut order);

                    // The sorter may have gone, and then nobody waits.
                    if sorted.send(order).is_err() {
                        break;
                    }
                }
            })
            .expect("the system starts the sorting thread");

        BoxSorter {
            asks,
            orders,
            order: None,
            spare: BoxOrder::default(),
            asked: false,
            head: None,
        }
    }

    /// Readies an order that holds for a head at `head` and returns whether
    /// the order changed.
    ///
    /// # Arguments
    ///
    /// 1. `reach`: how far from the head a box can hold an eye
    /// 2. `slack`: how far past `reach` the cover of a sort for a head at
    ///    rest reaches
    /// 3. `finest`: what [`BoxLists::sort`] picks the boxes that draw under
    pub fn follow(&mut self, head: [f32; 3], reach: f32, slack: f32, finest: f32) -> bool {
        // How far the head goes in `AHEAD` frames at its last frame's pace.
        let pace = self.head.map_or(0.0, |last| {
            let square: f32 = (0..3).map(|axis| (head[axis] - last[axis]).powi(2)).sum();

            AHEAD * square.sqrt()
        });

        self.head = Some(head);

        // An order picked under another detail is spent too.
        let spent = |order: &Option<BoxOrder>| {
            (order.as_ref()).is_none_or(|order| {
                order.spent(head, reach, slack, pace) || !order.picked_under(finest)
            })
        };

        let holds = |order: &Option<BoxOrder>| {
            (order.as_ref()).is_some_and(|order| order.holds(head, reach))
        };

        let mut changed = false;

        // A sort that landed takes a spent order's place.
        if self.asked
            && let Some(order) = self.landed()
        {
            let takes = spent(&self.order) && order.holds(head, reach);

            changed |= self.take(order, takes);
        }

        // A head outside its order's cover waits for the sort under way,
        // which may cover it.
        if self.asked && !holds(&self.order) {
            let order = self.orders.recv().expect(RUNS);
            let takes = order.holds(head, reach);

            changed |= self.take(order, takes);
        }

        // It waits for a sort from where it stands otherwise.
        if !holds(&self.order) {
            self.ask(head, reach + slack, finest);

            let order = self.orders.recv().expect(RUNS);

            changed |= self.take(order, true);
        }

        // The next sort starts before the head needs it and covers the
        // head's pace until it lands.
        if !self.asked && spent(&self.order) {
            self.ask(head, reach + slack + pace, finest);
        }

        changed
    }

    /// The order the last [`follow`](Self::follow) readied. Panics before
    /// the first one.
    pub fn order(&self) -> &BoxOrder {
        (self.order.as_ref()).expect("a follow readies an order before a view reads it")
    }

    /// Starts a sort from `head` whose cover reaches `covered`.
    fn ask(&mut self, head: [f32; 3], covered: f32, finest: f32) {
        let ask = Ask {
            head,
            covered,
            finest,
            order: mem::take(&mut self.spare),
        };

        self.asks.send(ask).expect(RUNS);
        self.asked = true;
    }

    /// The order of the sort under way once the thread has made it.
    fn landed(&self) -> Option<BoxOrder> {
        match self.orders.try_recv() {
            Ok(order) => Some(order),

            Err(TryRecvError::Empty) => None,

            Err(TryRecvError::Disconnected) => panic!("{RUNS}"),
        }
    }

    /// Takes `order` from the thread: as the order the boxes draw in where
    /// `takes`, and for its room otherwise. Returns `takes`.
    fn take(&mut self, order: BoxOrder, takes: bool) -> bool {
        self.asked = false;

        self.spare = if takes {
            self.order.replace(order).unwrap_or_default()
        } else {
            order
        };

        takes
    }
}

#[cfg(test)]
mod tests {
    use crate::{BoxOrder, BoxSorter, row_lists};
    use std::{sync::Arc, thread, time::Duration};

    const REACH: f32 = 0.5;
    const SLACK: f32 = 1.0;

    fn sorter() -> BoxSorter {
        BoxSorter::new(Arc::new(row_lists()))
    }

    /// Follows a head at `x` along the row. The order then holds for the
    /// head and lists what a sort from the order's place does.
    fn follow(sorter: &mut BoxSorter, x: f32) -> bool {
        let changed = sorter.follow([x, 0.0, 0.0], REACH, SLACK, 0.0);
        let order = sorter.order();
        let mut sorted = BoxOrder::default();

        row_lists().sort(order.from, order.covered, 0.0, &mut sorted);

        assert!(order.holds([x, 0.0, 0.0], REACH));
        assert_eq!(order.runs, sorted.runs);
        assert_eq!(order.boxes, sorted.boxes);
        assert_eq!(order.glow_runs, sorted.glow_runs);

        changed
    }

    /// Follows a head at rest at `x` until the sort under way lands.
    fn rest(sorter: &mut BoxSorter, x: f32) {
        for _ in 0..2000 {
            follow(sorter, x);

            if !sorter.asked {
                return;
            }

            thread::sleep(Duration::from_millis(1));
        }

        panic!("a sort lands within two seconds");
    }

    #[test]
    fn the_first_follow_sorts_and_a_head_at_rest_keeps_its_order() {
        let mut sorter = sorter();

        assert!(follow(&mut sorter, 2.0));
        assert_eq!(sorter.order().from, [2.0, 0.0, 0.0]);
        assert_eq!(sorter.order().covered, REACH + SLACK);

        assert!(!follow(&mut sorter, 2.0));
        assert!(!sorter.asked);
    }

    #[test]
    fn a_head_within_its_orders_cover_keeps_the_order() {
        let mut sorter = sorter();

        follow(&mut sorter, 0.0);

        // Each step leaves four more within the cover.
        for step in 1..=4 {
            assert!(!follow(&mut sorter, 0.125 * step as f32));
            assert!(!sorter.asked);
        }

        assert_eq!(sorter.order().from, [0.0; 3]);
    }

    #[test]
    fn a_sort_starts_before_the_head_leaves_its_orders_cover() {
        let mut sorter = sorter();

        follow(&mut sorter, 0.0);
        follow(&mut sorter, 0.125);

        // Four more steps of 0.25 m from 0.375 m end outside the cover.
        assert!(!follow(&mut sorter, 0.375));
        assert!(sorter.asked);

        // A head that stops there has no use for the sort.
        rest(&mut sorter, 0.375);

        assert_eq!(sorter.order().from, [0.0; 3]);
    }

    #[test]
    fn an_order_holds_for_a_head_that_walks_flies_and_jumps() {
        let mut sorter = sorter();
        let mut x = 0.0;

        // Steps a quarter of the slack long, steps three slacks long, and
        // a jump there and back.
        for step in [0.25; 12]
            .into_iter()
            .chain([3.0; 12])
            .chain([-500.0, 500.0])
        {
            x += step;

            follow(&mut sorter, x);
        }
    }

    #[test]
    fn a_head_at_rest_takes_a_new_order_once_the_detail_changes() {
        let mut sorter = sorter();
        let head = [2.0, 0.0, 0.0];

        assert!(sorter.follow(head, REACH, SLACK, 0.002));
        assert_eq!(sorter.order().finest, 0.002);

        // The rounding of a frame's eyes asks for no sort.
        assert!(!sorter.follow(head, REACH, SLACK, 0.002_001));
        assert!(!sorter.asked);

        // A new detail does, and the order holds until that sort lands.
        assert!(!sorter.follow(head, REACH, SLACK, 0.003));
        assert!(sorter.asked);
        assert_eq!(sorter.order().finest, 0.002);

        let lands = (0..2000).any(|_| {
            thread::sleep(Duration::from_millis(1));

            sorter.follow(head, REACH, SLACK, 0.003)
        });

        assert!(lands, "a sort lands within two seconds");
        assert_eq!(sorter.order().finest, 0.003);
        assert!(!sorter.asked);
    }

    #[test]
    fn a_head_at_rest_after_a_jump_keeps_the_cover_of_a_head_at_rest() {
        let mut sorter = sorter();

        follow(&mut sorter, 0.0);

        assert!(follow(&mut sorter, 500.0));
        assert_eq!(sorter.order().covered, REACH + SLACK);

        // The sort that covers the jump's pace lands and goes unused.
        rest(&mut sorter, 500.0);

        assert_eq!(sorter.order().from, [500.0, 0.0, 0.0]);
        assert_eq!(sorter.order().covered, REACH + SLACK);
    }

    #[test]
    fn a_head_at_rest_after_a_flight_takes_the_cover_of_a_head_at_rest() {
        let mut sorter = sorter();

        for step in 0..8 {
            follow(&mut sorter, 3.0 * step as f32);
        }

        // The flight's last order covers its pace too. The rest's sort
        // drops that.
        rest(&mut sorter, 21.0);

        assert_eq!(sorter.order().from, [21.0, 0.0, 0.0]);
        assert_eq!(sorter.order().covered, REACH + SLACK);
    }
}
