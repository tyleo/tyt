use crate::{Error, Result};

/// The part of the aim a step steers the frames' time to. It lies inside
/// the band a budget leaves alone, which keeps a step from the band's far
/// side.
const MARK: f64 = 0.96;

/// The part of the aim under which a budget gives back some of its cut.
const SLACK: f64 = 0.92;

/// Fits a view's frames to a time on the GPU. A budget holds a cut of 0 to
/// [`STEPS`](Self::STEPS) steps. The cut sets two things along their
/// ranges:
///
/// 1. The part of the target's width and height the view's boxes draw at,
///    as [`BoxView::draw_at`](crate::BoxView::draw_at) takes it
/// 2. The pixels a cell spans under which coarser copies draw, as
///    [`BoxView::merge_under`](crate::BoxView::merge_under) takes them
///
/// [`timed`](Self::timed) takes a reading of the frames' time and steps
/// the cut once. Frames over the aim deepen the cut. Frames far enough
/// under the aim give some back, and the cut rests while the frames run
/// between the two.
pub struct FrameBudget {
    /// The milliseconds a frame may take on the GPU.
    aim: f64,

    /// The part at no cut and at the whole cut.
    parts: [f64; 2],

    /// The detail at no cut and at the whole cut.
    details: [f64; 2],

    cut: u32,
}

impl FrameBudget {
    /// The steps of a whole cut.
    pub const STEPS: u32 = 16;

    /// A budget with no cut.
    ///
    /// # Arguments
    ///
    /// 1. `aim`: the milliseconds a frame may take on the GPU
    /// 2. `parts`: the most and then the least part of the target's width
    ///    and height the boxes draw at
    /// 3. `details`: the least and then the most pixels a cell spans under
    ///    which coarser copies draw
    ///
    /// Errors unless the aim is a number over 0, the parts are over 0 and
    /// at most 1, the details are numbers of 0 or more, and each range
    /// runs in its order.
    pub fn new(aim: f64, parts: [f64; 2], details: [f64; 2]) -> Result<Self> {
        let [most, least] = parts;
        let [finest, coarsest] = details;

        if !(aim.is_finite() && aim > 0.0) {
            return Err(Error::BudgetAim { aim });
        }

        if !(least > 0.0 && least <= most && most <= 1.0) {
            return Err(Error::BudgetParts { most, least });
        }

        if !(finest >= 0.0 && finest <= coarsest && coarsest.is_finite()) {
            return Err(Error::BudgetDetails { finest, coarsest });
        }

        Ok(FrameBudget {
            aim,
            parts,
            details,
            cut: 0,
        })
    }

    /// The part of the target's width and height the next frame's boxes
    /// draw at.
    pub fn part(&self) -> f64 {
        along(self.parts, self.cut)
    }

    /// The pixels a cell spans under which the next frame draws coarser
    /// copies.
    pub fn detail(&self) -> f64 {
        along(self.details, self.cut)
    }

    /// Takes the `milliseconds` a frame took on the GPU, as a reading of
    /// the frames drawn since the last one. A step moves the cut by as
    /// large a part of its steps as the reading lies off the mark, and by
    /// one step at least. A step stops short of the mark while the whole
    /// cut saves a frame less time than the mark.
    pub fn timed(&mut self, milliseconds: f64) {
        let off = (milliseconds / (self.aim * MARK) - 1.0).abs();
        let steps = ((off * f64::from(Self::STEPS)).round() as u32).max(1);

        if milliseconds > self.aim {
            self.cut = (self.cut + steps).min(Self::STEPS);
        } else if milliseconds < self.aim * SLACK {
            self.cut = self.cut.saturating_sub(steps);
        }
    }
}

/// The value `cut` steps along `range`, which runs from no cut to the
/// whole cut.
fn along(range: [f64; 2], cut: u32) -> f64 {
    let [none, whole] = range;

    none + (whole - none) * f64::from(cut) / f64::from(FrameBudget::STEPS)
}

#[cfg(test)]
mod tests {
    use crate::{Error, FrameBudget};

    /// A budget that aims at 9 ms between parts 0.7 and 0.5 and details
    /// 1.4 and 3.
    fn budget() -> FrameBudget {
        FrameBudget::new(9.0, [0.7, 0.5], [1.4, 3.0]).expect("the ranges run in their order")
    }

    #[test]
    fn a_budget_starts_with_no_cut() {
        let budget = budget();

        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 1.4);
    }

    #[test]
    fn frames_over_the_aim_deepen_the_cut_to_its_whole() {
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
    fn frames_under_the_slack_give_the_cut_back() {
        let mut budget = budget();

        budget.timed(40.0);
        assert_eq!(budget.part(), 0.5);

        // 8.1 ms lies a sixteenth under the mark, which takes one step.
        budget.timed(8.1);
        assert!((budget.part() - 0.5125).abs() < 1e-12);

        // A frame far under the mark gives most of the cut back at once.
        budget.timed(2.0);
        budget.timed(2.0);

        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 1.4);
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
    fn a_budget_takes_ranges_of_one_value() {
        let mut budget =
            FrameBudget::new(9.0, [0.7, 0.7], [0.0, 0.0]).expect("a range may hold one value");

        budget.timed(40.0);

        assert_eq!(budget.part(), 0.7);
        assert_eq!(budget.detail(), 0.0);
    }

    #[test]
    fn a_budget_refuses_an_aim_or_a_range_it_cannot_follow() {
        let budget = |aim, parts, details| FrameBudget::new(aim, parts, details).err();

        for aim in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                budget(aim, [0.7, 0.5], [1.4, 3.0]),
                Some(Error::BudgetAim { .. })
            ));
        }

        for parts in [[0.5, 0.7], [1.1, 0.5], [0.7, 0.0], [f64::NAN, 0.5]] {
            assert!(matches!(
                budget(9.0, parts, [1.4, 3.0]),
                Some(Error::BudgetParts { .. })
            ));
        }

        for details in [
            [3.0, 1.4],
            [-1.0, 3.0],
            [1.4, f64::INFINITY],
            [f64::NAN, 3.0],
        ] {
            assert!(matches!(
                budget(9.0, [0.7, 0.5], details),
                Some(Error::BudgetDetails { .. })
            ));
        }
    }
}
