use crate::{AppMemory, LogLine, TAG};
use std::fmt::{Display, Formatter, Result as FmtResult};

/// The tag of the runtime's lines, one a second, with its frame rate.
const VRAPI: &str = "VrApi";

/// What the log showed of a pin's frames once they settled.
#[derive(Debug, Default, PartialEq)]
pub struct StandReport {
    /// The p50 and p99 of the app's GPU milliseconds a frame, one pair a
    /// window of frames.
    pub windows: Vec<[f64; 2]>,

    /// The budget's lines, after `budget over <n> frames: `.
    pub budgets: Vec<String>,

    /// The runtime's frames a second and its count of the app's GPU
    /// milliseconds a frame, one pair a second.
    pub rates: Vec<(u32, f64)>,

    /// The app's memory as the pin ended.
    pub memory: Option<AppMemory>,
}

impl StandReport {
    /// Takes in what `line` says of the frames.
    pub fn take(&mut self, line: &LogLine) {
        if line.tag == VRAPI {
            self.rates.extend(rate(&line.message));
        } else if line.tag == TAG {
            let message = line.message.as_str();

            if let Some(window) = message.strip_prefix("b0 app gpu frame time, window ") {
                self.windows.extend(percentiles(window));
            } else if let Some(budget) = message.strip_prefix("budget over ") {
                self.budgets
                    .extend(budget.split_once(": ").map(|(_, cut)| cut.to_owned()));
            }
        }
    }
}

impl Display for StandReport {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let windows: Vec<_> = (self.windows.iter())
            .map(|[p50, p99]| format!("p50 {p50:.3} p99 {p99:.3}"))
            .collect();

        if windows.is_empty() {
            writeln!(f, "  app gpu: no window settled")?;
        } else {
            writeln!(f, "  app gpu: {}", windows.join(", "))?;
        }

        for budget in &self.budgets {
            writeln!(f, "  budget: {budget}")?;
        }

        let fps = self.rates.iter().map(|&(fps, _)| fps);
        let app = self.rates.iter().map(|&(_, app)| app);

        if let (Some(least), Some(most)) = (fps.clone().min(), fps.max()) {
            let slowest = app.clone().fold(f64::MIN, f64::max);
            let fastest = app.fold(f64::MAX, f64::min);

            writeln!(
                f,
                "  vrapi: {least} to {most} fps, app {fastest:.2} to {slowest:.2} ms"
            )?;
        }

        if let Some(memory) = self.memory {
            writeln!(f, "  memory: {memory}")?;
        }

        Ok(())
    }
}

/// The p50 and p99 in `window`, the rest of the app's line for a window of
/// frames: `<n> of <count> frames: p50 <ms>, p99 <ms>, <unit>`.
fn percentiles(window: &str) -> Option<[f64; 2]> {
    let (_, values) = window.split_once(": ")?;
    let mut values = values.split(", ");

    let p50 = values.next()?.strip_prefix("p50 ")?.parse().ok()?;
    let p99 = values.next()?.strip_prefix("p99 ")?.parse().ok()?;

    Some([p50, p99])
}

/// The frames a second and the app's GPU milliseconds in `message`, the
/// runtime's comma-separated `FPS=<rate>/<target>` and `App=<ms>ms`.
fn rate(message: &str) -> Option<(u32, f64)> {
    let field = |key: &str| message.split(',').find_map(|field| field.strip_prefix(key));

    let (fps, _) = field("FPS=")?.split_once('/')?;
    let app = field("App=")?.strip_suffix("ms")?;

    Some((fps.parse().ok()?, app.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(tag: &str, message: &str) -> LogLine {
        LogLine {
            time: 0.0,
            pid: 7,
            level: 'I',
            tag: tag.to_owned(),
            module: None,
            message: message.to_owned(),
        }
    }

    #[test]
    fn the_report_takes_windows_budgets_and_rates() {
        let mut report = StandReport::default();

        for (tag, message) in [
            (
                TAG,
                "b0 app gpu frame time, window 4 of 600 frames: p50 9.118, p99 9.133, \
                 MILLISECONDS",
            ),
            (
                TAG,
                "b0 compositor gpu frame time, window 4 of 600 frames: p50 0.807, p99 0.871, \
                 MILLISECONDS",
            ),
            (
                TAG,
                "budget over 600 frames: part 0.5882 from 0.5875 to 0.6250, detail 2.29 from \
                 2.00 to 2.30",
            ),
            (
                VRAPI,
                "FPS=90/90,Prd=40ms,Tear=0,Early=0,TW=1.69ms,App=9.12ms,GD=0.00ms",
            ),
            (TAG, "pin: table"),
        ] {
            report.take(&line(tag, message));
        }

        assert_eq!(
            report,
            StandReport {
                windows: vec![[9.118, 9.133]],
                budgets: vec![
                    "part 0.5882 from 0.5875 to 0.6250, detail 2.29 from 2.00 to 2.30".to_owned()
                ],
                rates: vec![(90, 9.12)],
                memory: None,
            }
        );
    }

    #[test]
    fn the_report_prints_a_line_a_kind() {
        let report = StandReport {
            windows: vec![[9.118, 9.133], [9.11, 9.14]],
            budgets: vec!["part 0.5882".to_owned()],
            rates: vec![(90, 9.12), (91, 9.07)],
            memory: Some(AppMemory {
                gpu: 1565,
                gpu_most: 1600,
                resident: 2100,
            }),
        };

        assert_eq!(
            report.to_string(),
            "  app gpu: p50 9.118 p99 9.133, p50 9.110 p99 9.140\n  budget: part 0.5882\n  \
             vrapi: 90 to 91 fps, app 9.07 to 9.12 ms\n  memory: gpu 1565 MB, most 1600 MB, \
             resident 2100 MB\n"
        );
    }
}
