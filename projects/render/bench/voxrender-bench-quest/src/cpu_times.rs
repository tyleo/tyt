use std::time::Instant;

/// The frames each log covers.
const FRAMES: usize = 600;

/// The milliseconds a stretch of each frame's work takes on the CPU, logged
/// a window of frames at a time.
pub struct CpuTimes {
    /// The name each log line starts with.
    work: &'static str,

    /// The milliseconds of each frame since the last log.
    times: Vec<f64>,
}

impl CpuTimes {
    /// The times of `work`.
    pub fn new(work: &'static str) -> Self {
        CpuTimes {
            work,
            times: Vec::with_capacity(FRAMES),
        }
    }

    /// Counts the time since `start` as a frame's. Logs the window's mean,
    /// p99, and most once it fills.
    pub fn count(&mut self, start: Instant) {
        self.times.push(start.elapsed().as_secs_f64() * 1e3);

        if self.times.len() < FRAMES {
            return;
        }

        self.times.sort_by(f64::total_cmp);

        log::info!(
            "{}: {:.3} ms a frame on the CPU over {FRAMES} frames, p99 {:.3}, most {:.3}",
            self.work,
            self.times.iter().sum::<f64>() / FRAMES as f64,
            self.times[(FRAMES * 99).div_ceil(100) - 1],
            self.times[FRAMES - 1]
        );

        self.times.clear();
    }
}
