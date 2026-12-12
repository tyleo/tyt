use crate::{Error, Result};
use std::collections::VecDeque;

/// Watches when a runtime shows each frame and tells when enough of the
/// last frames showed late. A frame shows late where it shows two or more
/// display periods after the frame before it.
pub struct LateFrames {
    /// The late frames of the window that tell.
    late: usize,

    /// The frames the window holds.
    window: usize,

    /// The display periods each frame of the window showed after the one
    /// before it, the oldest first.
    periods: VecDeque<i64>,

    /// When the last frame shows, in nanoseconds.
    shown: Option<i64>,
}

impl LateFrames {
    /// A watch that tells once `late` of the last `window` frames showed
    /// late.
    ///
    /// Errors unless `late` is at least 1 and at most `window`.
    pub fn new(late: usize, window: usize) -> Result<Self> {
        if !(late >= 1 && late <= window) {
            return Err(Error::LateFrames { late, window });
        }

        Ok(LateFrames {
            late,
            window,
            periods: VecDeque::with_capacity(window),
            shown: None,
        })
    }

    /// Takes when the runtime shows the next frame, `at` nanoseconds on its
    /// clock, where a frame that keeps up shows a `period` of nanoseconds
    /// after the one before.
    ///
    /// Once enough frames of the window showed late, clears the window and
    /// returns the milliseconds each late frame took at least. A frame that
    /// shows n periods after the one before took n - 1 of them at least.
    pub fn shown(&mut self, at: i64, period: i64) -> Option<f64> {
        let last = self.shown.replace(at)?;
        let periods = (2 * (at - last) + period) / (2 * period);

        if self.periods.len() == self.window {
            self.periods.pop_front();
        }

        self.periods.push_back(periods);

        let late = self.periods.iter().filter(|&&periods| periods >= 2);

        if late.clone().count() < self.late {
            return None;
        }

        let least = *late.min().expect("the window holds a late frame");

        self.periods.clear();

        Some((least - 1) as f64 * period as f64 / 1e6)
    }

    /// Forgets the frames before the next.
    pub fn restart(&mut self) {
        self.periods.clear();
        self.shown = None;
    }
}

#[cfg(test)]
mod tests {
    use crate::{Error, LateFrames};

    /// A display period of 90 frames a second, in nanoseconds.
    const PERIOD: i64 = 11_111_111;

    /// Feeds `frames` each frame's display periods after the one before.
    /// Returns what each frame told.
    fn show(frames: &mut LateFrames, periods: &[i64]) -> Vec<Option<f64>> {
        let mut at = 0;

        frames.shown(at, PERIOD);

        periods
            .iter()
            .map(|periods| {
                at += periods * PERIOD;

                frames.shown(at, PERIOD)
            })
            .collect()
    }

    #[test]
    fn frames_that_keep_up_tell_nothing() {
        let mut frames = LateFrames::new(1, 10).expect("1 of 10 tells");

        assert!(show(&mut frames, &[1; 200]).iter().all(Option::is_none));
    }

    #[test]
    fn enough_late_frames_in_the_window_tell_a_period_each() {
        let mut frames = LateFrames::new(3, 10).expect("3 of 10 tells");

        let told = show(&mut frames, &[1, 2, 1, 2, 1, 1, 2]);

        assert!(told[..6].iter().all(Option::is_none));
        assert!((told[6].expect("the third late frame tells") - 11.111111).abs() < 1e-9);
    }

    #[test]
    fn late_frames_spread_past_the_window_tell_nothing() {
        let mut frames = LateFrames::new(3, 10).expect("3 of 10 tells");

        let periods: Vec<_> = (0..120).map(|i| if i % 6 == 0 { 2 } else { 1 }).collect();

        assert!(show(&mut frames, &periods).iter().all(Option::is_none));
    }

    #[test]
    fn the_least_late_frame_tells_its_time() {
        let mut frames = LateFrames::new(3, 10).expect("3 of 10 tells");

        let told = show(&mut frames, &[3, 4, 3]);

        assert!((told[2].expect("the third late frame tells") - 22.222222).abs() < 1e-9);

        let told = show(&mut frames, &[3, 2, 4]);

        assert!((told[2].expect("the third late frame tells") - 11.111111).abs() < 1e-9);
    }

    #[test]
    fn a_window_that_told_waits_for_new_late_frames() {
        let mut frames = LateFrames::new(2, 10).expect("2 of 10 tells");

        let told = show(&mut frames, &[2, 2, 2, 1, 2]);

        assert_eq!(told.iter().filter(|told| told.is_some()).count(), 2);
        assert!(told[1].is_some());
        assert!(told[4].is_some());
    }

    #[test]
    fn a_restart_forgets_the_frames_before() {
        let mut frames = LateFrames::new(2, 10).expect("2 of 10 tells");

        show(&mut frames, &[2]);
        frames.restart();

        // The first frame after the restart shows long after the last.
        let mut at = PERIOD * 1000;

        assert!(frames.shown(at, PERIOD).is_none());

        at += 2 * PERIOD;

        assert!(frames.shown(at, PERIOD).is_none());
    }

    #[test]
    fn a_watch_refuses_counts_that_cannot_tell() {
        for (late, window) in [(0, 10), (11, 10), (0, 0)] {
            assert!(matches!(
                LateFrames::new(late, window),
                Err(Error::LateFrames { .. })
            ));
        }
    }
}
