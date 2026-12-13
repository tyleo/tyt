use crate::{BoxLists, BoxOrder, EyeField, SightCover};
use std::{
    mem,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread::Builder,
};

/// The frames of a head's pace and of its eyes' swing that a sort asked
/// for ahead of need covers past the slack. Such a sort lands a frame or
/// two after its ask.
const AHEAD: f32 = 4.0;

/// Why a channel to the sorting thread never closes under a sorter.
const RUNS: &str = "the sorting thread runs while its sorter lives";

/// Keeps a view's boxes sorted for a head that moves and turns. A thread
/// of the sorter's makes each sort. [`follow`](Self::follow) asks for the
/// next sort before the head needs it and takes its order once it lands.
///
/// A frame waits on a sort only where the head leaves its order's cover
/// before the next order lands: on the first frame, after a jump, and as a
/// fast flight or a fast turn starts.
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

    /// What the eyes saw at the last [`follow`](Self::follow).
    fields: Option<[EyeField; 2]>,
}

/// A sort for the thread to make, as [`BoxLists::sort`] takes it.
struct Ask {
    head: [f32; 3],

    covered: f32,

    finest: f32,

    sight: SightCover,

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
                        sight,
                        mut order,
                    } = ask;

                    lists.sort(head, covered, finest, &sight, &mut order);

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
            fields: None,
        }
    }

    /// Readies an order that holds for a head at `head` whose eyes see
    /// `fields` and returns whether the order changed.
    ///
    /// # Arguments
    ///
    /// 1. `reach`: how far from the head a box can hold an eye
    /// 2. `slack`: how far past `reach` the cover of a sort for a head at
    ///    rest reaches
    /// 3. `finest`: what [`BoxLists::sort`] picks the boxes that draw under
    /// 4. `turn`: how many degrees past `fields` the sight of a sort for a
    ///    head at rest reaches
    pub fn follow(
        &mut self,
        head: [f32; 3],
        reach: f32,
        slack: f32,
        finest: f32,
        fields: &[EyeField; 2],
        turn: f32,
    ) -> bool {
        // How far the head goes in `AHEAD` frames at its last frame's pace.
        let pace = self.head.map_or(0.0, |last| {
            let square: f32 = (0..3).map(|axis| (head[axis] - last[axis]).powi(2)).sum();

            AHEAD * square.sqrt()
        });

        // How far a corner of the fields moves in as many frames.
        let swing = self.fields.map_or(0.0, |last| {
            let turned = (fields.iter().zip(&last))
                .map(|(field, last)| field.turned_from(last))
                .fold(0.0, f32::max);

            AHEAD * turned
        });

        self.head = Some(head);
        self.fields = Some(*fields);

        // An order picked under another detail is spent too.
        let spent = |order: &Option<BoxOrder>| {
            (order.as_ref()).is_none_or(|order| {
                order.spent(head, reach, slack, pace)
                    || order.sight.spent(fields, turn, swing)
                    || !order.picked_under(finest)
            })
        };

        let holds = |order: &Option<BoxOrder>| {
            (order.as_ref()).is_some_and(|order| order.holds(head, reach, fields))
        };

        let mut changed = false;

        // A sort that landed takes a spent order's place.
        if self.asked
            && let Some(order) = self.landed()
        {
            let takes = spent(&self.order) && order.holds(head, reach, fields);

            changed |= self.take(order, takes);
        }

        // A head outside its order's cover waits for the sort under way,
        // which may cover it.
        if self.asked && !holds(&self.order) {
            let order = self.orders.recv().expect(RUNS);
            let takes = order.holds(head, reach, fields);

            changed |= self.take(order, takes);
        }

        // It waits for a sort from where it stands otherwise.
        if !holds(&self.order) {
            self.ask(head, reach + slack, finest, SightCover::new(fields, turn));

            let order = self.orders.recv().expect(RUNS);

            changed |= self.take(order, true);
        }

        // The next sort starts before the head needs it and covers the
        // head's pace and the eyes' swing until it lands.
        if !self.asked && spent(&self.order) {
            let sight = SightCover::new(fields, turn + swing);

            self.ask(head, reach + slack + pace, finest, sight);
        }

        changed
    }

    /// The order the last [`follow`](Self::follow) readied. Panics before
    /// the first one.
    pub fn order(&self) -> &BoxOrder {
        (self.order.as_ref()).expect("a follow readies an order before a view reads it")
    }

    /// Starts a sort from `head` whose cover reaches `covered`.
    fn ask(&mut self, head: [f32; 3], covered: f32, finest: f32, sight: SightCover) {
        let ask = Ask {
            head,
            covered,
            finest,
            sight,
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
    use crate::{BoxOrder, BoxSorter, SightCover, row_fields, row_lists};
    use std::{sync::Arc, thread, time::Duration};

    const REACH: f32 = 0.5;
    const SLACK: f32 = 1.0;
    const TURN: f32 = 10.0;

    /// The yaw of eyes that look down the row.
    const DOWN_THE_ROW: f64 = -90.0;

    fn sorter() -> BoxSorter {
        BoxSorter::new(Arc::new(row_lists()))
    }

    /// Follows a head at `x` along the row that looks down it.
    fn follow(sorter: &mut BoxSorter, x: f32) -> bool {
        look(sorter, x, DOWN_THE_ROW)
    }

    /// Follows a head at `x` along the row whose eyes look down -Z turned
    /// `yaw` degrees about +Y. The order then holds for the head and lists
    /// what a sort from the order's place does.
    fn look(sorter: &mut BoxSorter, x: f32, yaw: f64) -> bool {
        let fields = row_fields(yaw);
        let changed = sorter.follow([x, 0.0, 0.0], REACH, SLACK, 0.0, &fields, TURN);
        let order = sorter.order();
        let mut sorted = BoxOrder::default();

        row_lists().sort(order.from, order.covered, 0.0, &order.sight, &mut sorted);

        assert!(order.holds([x, 0.0, 0.0], REACH, &fields));
        assert_eq!(order.runs, sorted.runs);
        assert_eq!(order.boxes, sorted.boxes);
        assert_eq!(order.glow_runs, sorted.glow_runs);

        changed
    }

    /// Follows a head at rest at `x` until the sort under way lands.
    fn rest(sorter: &mut BoxSorter, x: f32) {
        rest_looking(sorter, x, DOWN_THE_ROW);
    }

    /// Follows a head at rest at `x` whose eyes look as in [`look`] until
    /// the sort under way lands.
    fn rest_looking(sorter: &mut BoxSorter, x: f32, yaw: f64) {
        for _ in 0..2000 {
            look(sorter, x, yaw);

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
        let fields = row_fields(DOWN_THE_ROW);

        assert!(sorter.follow(head, REACH, SLACK, 0.002, &fields, TURN));
        assert_eq!(sorter.order().finest, 0.002);

        // The rounding of a frame's eyes asks for no sort.
        assert!(!sorter.follow(head, REACH, SLACK, 0.002_001, &fields, TURN));
        assert!(!sorter.asked);

        // A new detail does, and the order holds until that sort lands.
        assert!(!sorter.follow(head, REACH, SLACK, 0.003, &fields, TURN));
        assert!(sorter.asked);
        assert_eq!(sorter.order().finest, 0.002);

        let lands = (0..2000).any(|_| {
            thread::sleep(Duration::from_millis(1));

            sorter.follow(head, REACH, SLACK, 0.003, &fields, TURN)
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

    #[test]
    fn a_sort_starts_before_the_eyes_turn_out_of_their_orders_sight() {
        let mut sorter = sorter();

        look(&mut sorter, 0.0, 0.0);

        // A degree a frame.
        let asked = (1..10).find(|&yaw| {
            assert!(!look(&mut sorter, 0.0, f64::from(yaw)));

            sorter.asked
        });

        assert!(asked.is_some(), "a sort starts within the turn");
        assert_eq!(
            sorter.order().sight,
            SightCover::new(&row_fields(0.0), TURN)
        );
    }

    #[test]
    fn an_order_holds_for_eyes_that_turn_slowly_and_fast_and_snap() {
        let mut sorter = sorter();
        let mut yaw = 0.0;

        // Turns of a degree a frame, of 20 degrees a frame, and a snap
        // around and back.
        for step in [1.0; 40]
            .into_iter()
            .chain([20.0; 20])
            .chain([180.0, -180.0])
        {
            yaw += step;

            look(&mut sorter, 0.0, yaw);
        }
    }

    #[test]
    fn eyes_at_rest_after_a_fast_turn_take_the_sight_of_eyes_at_rest() {
        let mut sorter = sorter();

        for step in 0..8 {
            look(&mut sorter, 0.0, 5.0 * f64::from(step));
        }

        // The turn's last order covers its swing too. The rest's sort drops
        // that.
        rest_looking(&mut sorter, 0.0, 35.0);

        assert_eq!(
            sorter.order().sight,
            SightCover::new(&row_fields(35.0), TURN)
        );
    }
}
