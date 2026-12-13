use crate::{Error, Result};

/// The part of the aim a budget steers the frames' time to. A step that
/// lands a little past the mark still lands under the aim.
const MARK: f64 = 0.96;

/// The part of the aim under which a budget that knows no step's cost
/// tries one step of a rise.
const SLACK: f64 = 0.92;

/// The readings a rise's measured cost holds for. A cost measured while
/// the view changed is wrong. A rise it holds back waits that many
/// readings at most.
const KEPT: u32 = 32;

/// Fits a view's frames to a time on the GPU. A budget holds a cut, the
/// steps a view draws below its best. The cut passes three rungs: the view
/// at its best, the view as it starts, and the view at its least. A rung
/// sets two things:
///
/// 1. The part of the target's width and height the view's boxes draw at,
///    as [`BoxView::draw_at`](crate::BoxView::draw_at) takes it
/// 2. The pixels a cell spans under which coarser copies draw, as
///    [`BoxView::merge_under`](crate::BoxView::merge_under) takes them
///
/// [`STEPS`](Self::STEPS) steps lie between two rungs that differ. A step
/// moves both things evenly from one rung toward the next.
///
/// [`timed`](Self::timed) takes a reading of the frames' time and moves
/// the cut once. Frames over the aim deepen the cut. Frames under the aim
/// rise toward the best rung while the time they leave free holds what a
/// step costs. The cut rests otherwise.
pub struct FrameBudget {
    /// The milliseconds a frame may take on the GPU.
    aim: f64,

    /// The part at the best rung, at the start, and at the least rung.
    parts: [f64; 3],

    /// The detail at the best rung, at the start, and at the least rung.
    details: [f64; 3],

    /// The cut at the start.
    start: u32,

    /// The cut at the least rung.
    whole: u32,

    cut: u32,

    /// The reading the last rise followed and the rise's steps, until the
    /// next reading shows what the rise cost.
    rose: Option<(f64, u32)>,

    /// The milliseconds each step of the last rise added to a frame, and
    /// the readings the cost still holds for.
    cost: Option<(f64, u32)>,

    /// Whether the next reading holds frames from before a
    /// [`restart`](Self::restart).
    stale: bool,
}

impl FrameBudget {
    /// The steps between two rungs that differ.
    pub const STEPS: u32 = 16;

    /// A budget at its start.
    ///
    /// # Arguments
    ///
    /// 1. `aim`: the milliseconds a frame may take on the GPU
    /// 2. `parts`: the part of the target's width and height the boxes
    ///    draw at on the best rung, at the start, and on the least rung
    /// 3. `details`: the pixels a cell spans under which coarser copies
    ///    draw on the best rung, at the start, and on the least rung
    ///
    /// Errors unless the aim is a number over 0, the parts are over 0 and
    /// at most 1 with none over the one before it, and the details are
    /// numbers of 0 or more with none under the one before it.
    pub fn new(aim: f64, parts: [f64; 3], details: [f64; 3]) -> Result<Self> {
        if !(aim.is_finite() && aim > 0.0) {
            return Err(Error::BudgetAim { aim });
        }

        let [most, start, least] = parts;

        if !(least > 0.0 && least <= start && start <= most && most <= 1.0) {
            return Err(Error::BudgetParts { parts });
        }

        let [finest, start, coarsest] = details;

        if !(finest >= 0.0 && finest <= start && start <= coarsest && coarsest.is_finite()) {
            return Err(Error::BudgetDetails { details });
        }

        // Two rungs that match have no step between them.
        let steps = |upper: usize| {
            let differs = parts[upper] != parts[upper + 1] || details[upper] != details[upper + 1];

            if differs { Self::STEPS } else { 0 }
        };

        let start = steps(0);

        Ok(FrameBudget {
            aim,
            parts,
            details,
            start,
            whole: start + steps(1),
            cut: start,
            rose: None,
            cost: None,
            stale: false,
        })
    }

    /// The part of the target's width and height the next frame's boxes
    /// draw at.
    pub fn part(&self) -> f64 {
        self.along(self.parts)
    }

    /// The pixels a cell spans under which the next frame draws coarser
    /// copies.
    pub fn detail(&self) -> f64 {
        self.along(self.details)
    }

    /// Returns the budget to its start for a view it has not timed. The
    /// next reading moves nothing because frames from before the view
    /// share it.
    pub fn restart(&mut self) {
        self.cut = self.start;
        self.rose = None;
        self.cost = None;
        self.stale = true;
    }

    /// Takes word that the frames took `milliseconds` at least, ahead of
    /// the reading that holds them. Over the aim, the cut deepens as for a
    /// reading of that time. The next reading then moves nothing because
    /// frames from before the cut share it.
    pub fn late(&mut self, milliseconds: f64) {
        if milliseconds > self.aim {
            self.deepen(milliseconds);
            self.rose = None;
            self.stale = true;
        }
    }

    /// Takes the `milliseconds` a frame took on the GPU, as a reading of
    /// the frames drawn since the last one.
    ///
    /// A reading over the aim deepens the cut by as large a part of
    /// [`STEPS`](Self::STEPS) as the reading lies over the mark, and by
    /// one step at least.
    ///
    /// A reading under the mark leaves time free in a frame. The budget
    /// rises by the steps that fit in that time at what each step of the
    /// last rise cost, which the reading after that rise measured. A
    /// budget that knows no cost rises one step where the reading lies
    /// under the slack. A rise that took the frames over the aim then
    /// waits until the frames leave its cost free, or until the cost grows
    /// old.
    pub fn timed(&mut self, milliseconds: f64) {
        if self.stale {
            self.stale = false;

            return;
        }

        let mark = self.aim * MARK;
        let least = self.aim * (MARK - SLACK);

        self.cost = match (self.rose.take(), self.cost) {
            // A step costs no less than the mark lies over the slack. A
            // view that grew lighter as it rose then gives no leap.
            (Some((before, steps)), _) => Some((
                ((milliseconds - before) / f64::from(steps)).max(least),
                KEPT,
            )),

            (None, Some((cost, kept))) if kept > 1 => Some((cost, kept - 1)),

            (None, _) => None,
        };

        if milliseconds > self.aim {
            self.deepen(milliseconds);

            return;
        }

        let free = mark - milliseconds;

        // A cast takes a time over the mark to no step.
        let steps = match self.cost {
            Some((cost, _)) => (free / cost) as u32,
            None => u32::from(free >= least),
        }
        .min(self.cut);

        if steps > 0 {
            self.cut -= steps;
            self.rose = Some((milliseconds, steps));
        }
    }

    /// Deepens the cut for a reading of `milliseconds` over the aim.
    fn deepen(&mut self, milliseconds: f64) {
        let over = milliseconds / (self.aim * MARK) - 1.0;
        let steps = ((over * f64::from(Self::STEPS)).round() as u32).max(1);

        self.cut = (self.cut + steps).min(self.whole);
    }

    /// The value at the cut along `rungs`, which hold a value at the best
    /// rung, at the start, and at the least rung.
    fn along(&self, rungs: [f64; 3]) -> f64 {
        let [best, start, least] = rungs;

        let (from, to, steps, span) = if self.cut < self.start {
            (best, start, self.cut, self.start)
        } else {
            (start, least, self.cut - self.start, self.whole - self.start)
        };

        if span == 0 {
            return from;
        }

        from + (to - from) * f64::from(steps) / f64::from(span)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Error, FrameBudget};

    /// A budget that aims at 9 ms. Its parts run from 1 through 0.7 to 0.5
    /// and its details from 1 through 1.4 to 3.
    fn budget() -> FrameBudget {
        FrameBudget::new(9.0, [1.0, 0.7, 0.5], [1.0, 1.4, 3.0]).expect("the rungs run in order")
    }

    /// Feeds `budget` the time `frame` gives its part, once for each of
    /// `readings`. Returns how many of the times lay over 9 ms.
    fn run(budget: &mut FrameBudget, readings: u32, frame: impl Fn(f64) -> f64) -> u32 {
        let mut over = 0;

        for _ in 0..readings {
            let milliseconds = frame(budget.part());

            over += u32::from(milliseconds > 9.0);
            budget.timed(milliseconds);
        }

        over
    }

    #[test]
    fn a_budget_starts_at_its_start() {
        let budget = budget();

        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 1.4);
    }

    #[test]
    fn frames_over_the_aim_deepen_the_cut_to_the_least_rung() {
        let mut budget = budget();

        // 9.72 ms lies an eighth over the mark, which takes two steps.
        budget.timed(9.72);

        assert!((budget.part() - 0.675).abs() < 1e-12);
        assert!((budget.detail() - 1.6).abs() < 1e-12);

        budget.timed(40.0);

        assert_eq!(budget.part(), 0.5);
        assert_eq!(budget.detail(), 3.0);
    }

    #[test]
    fn late_frames_over_the_aim_deepen_the_cut_and_pass_one_reading() {
        let mut budget = budget();

        budget.late(9.72);

        assert!((budget.part() - 0.675).abs() < 1e-12);

        budget.timed(40.0);
        assert!((budget.part() - 0.675).abs() < 1e-12);

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.5);
    }

    #[test]
    fn late_frames_under_the_aim_move_nothing() {
        let mut budget = budget();

        budget.late(8.0);
        assert_eq!(budget.part(), 0.7);

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.5);
    }

    #[test]
    fn a_first_rise_takes_one_step() {
        let mut budget = budget();

        budget.timed(2.0);

        assert!((budget.part() - 0.71875).abs() < 1e-12);
        assert!((budget.detail() - 1.375).abs() < 1e-12);
    }

    #[test]
    fn a_rise_takes_the_steps_its_cost_fits_in_the_free_time() {
        let mut budget = budget();

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.5);

        // A step up from 6 ms costs 0.5 ms. The 2.14 ms under the mark
        // then hold four more.
        budget.timed(6.0);
        assert!((budget.part() - 0.5125).abs() < 1e-12);

        budget.timed(6.5);
        assert!((budget.part() - 0.5625).abs() < 1e-12);
    }

    #[test]
    fn frames_with_time_to_spare_rise_to_the_best_rung() {
        let mut budget = budget();

        // A frame that takes 7 ms at its best.
        let over = run(&mut budget, 12, |part| 2.0 + 5.0 * part * part);

        assert_eq!(over, 0);
        assert_eq!(budget.part(), 1.0);
        assert_eq!(budget.detail(), 1.0);
    }

    #[test]
    fn the_cut_rests_between_the_slack_and_the_aim() {
        let mut budget = budget();

        budget.timed(9.72);

        for milliseconds in [8.3, 8.64, 9.0] {
            budget.timed(milliseconds);

            assert!((budget.part() - 0.675).abs() < 1e-12);
        }
    }

    #[test]
    fn a_cut_settles_a_frame_whose_time_follows_it() {
        let mut budget = budget();

        // A frame of 6.8 ms the cut leaves alone and 5.8 ms it takes away
        // by its depth.
        let frame = |budget: &FrameBudget| 6.8 + 5.8 * (budget.part() - 0.5) / 0.2;
        let mut steps = 0;

        while frame(&budget) > 9.0 {
            let milliseconds = frame(&budget);

            budget.timed(milliseconds);
            steps += 1;

            assert!(steps <= 4, "the cut settles within four steps");
        }

        // No step went past the slack.
        assert!(frame(&budget) >= 9.0 * 0.92);

        let settled = budget.part();
        let milliseconds = frame(&budget);

        budget.timed(milliseconds);
        assert_eq!(budget.part(), settled);
    }

    #[test]
    fn a_rise_stops_under_the_aim_of_a_frame_whose_time_follows_it() {
        let mut budget = budget();

        // A frame that takes 16 ms at its best and 8.86 ms at the start.
        let frame = |part: f64| 2.0 + 14.0 * part * part;

        budget.timed(40.0);

        let over = run(&mut budget, 64, frame);

        // The rise ends within a step of the slack.
        assert_eq!(over, 0);
        assert!(frame(budget.part()) > 9.0 * 0.92 - 0.5);
    }

    #[test]
    fn a_rise_that_went_over_the_aim_waits_for_its_cost() {
        let mut budget = budget();

        // Each step up from the start adds 1.2 ms to a frame of 8.2 ms,
        // which no step fits under the aim.
        let frame = |part: f64| 8.2 + 1.2 * (part - 0.7) / 0.01875;

        let over = run(&mut budget, 50, frame);

        // One rise tries the step. One more tries it once the cost grows
        // old.
        assert_eq!(over, 2);
        assert_eq!(budget.part(), 0.7);

        // A frame that leaves the cost free rises again.
        let over = run(&mut budget, 2, |part| frame(part) - 1.5);

        assert_eq!(over, 0);
        assert!((budget.part() - 0.71875).abs() < 1e-12);
    }

    #[test]
    fn rungs_that_match_hold_no_step() {
        let mut budget =
            FrameBudget::new(9.0, [0.7, 0.7, 0.5], [1.4, 1.4, 3.0]).expect("rungs may match");

        budget.timed(2.0);

        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 1.4);

        budget.timed(9.72);

        assert!((budget.part() - 0.675).abs() < 1e-12);

        let mut budget =
            FrameBudget::new(9.0, [0.7, 0.7, 0.7], [0.0, 0.0, 0.0]).expect("rungs may match");

        budget.timed(40.0);

        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 0.0);
    }

    #[test]
    fn a_restart_returns_to_the_start_and_passes_one_reading() {
        let mut budget = budget();

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.5);

        budget.restart();
        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 1.4);

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.7);

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.5);
    }

    #[test]
    fn a_budget_refuses_an_aim_or_rungs_it_cannot_follow() {
        let budget = |aim, parts, details| FrameBudget::new(aim, parts, details).err();

        for aim in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                budget(aim, [1.0, 0.7, 0.5], [1.0, 1.4, 3.0]),
                Some(Error::BudgetAim { .. })
            ));
        }

        for parts in [
            [0.5, 0.7, 1.0],
            [0.6, 0.7, 0.5],
            [1.0, 0.4, 0.5],
            [1.1, 0.7, 0.5],
            [1.0, 0.7, 0.0],
            [f64::NAN, 0.7, 0.5],
        ] {
            assert!(matches!(
                budget(9.0, parts, [1.0, 1.4, 3.0]),
                Some(Error::BudgetParts { .. })
            ));
        }

        for details in [
            [3.0, 1.4, 1.0],
            [1.5, 1.4, 3.0],
            [1.0, 3.5, 3.0],
            [-1.0, 1.4, 3.0],
            [1.0, 1.4, f64::INFINITY],
            [f64::NAN, 1.4, 3.0],
        ] {
            assert!(matches!(
                budget(9.0, [1.0, 0.7, 0.5], details),
                Some(Error::BudgetDetails { .. })
            ));
        }
    }
}
