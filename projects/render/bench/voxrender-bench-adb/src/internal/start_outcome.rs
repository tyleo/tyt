use crate::{LogLine, TAG};
use std::fmt::{Display, Formatter, Result as FmtResult};

/// The module whose error lines end the app.
const MAIN: &str = "voxrender_bench_quest::android_main";

/// How a start of the app ended.
#[derive(Clone, Debug, PartialEq)]
pub enum StartOutcome {
    /// The first model loaded in `milliseconds`, from its baked file or
    /// built. `line` is the app's line for it.
    Landed {
        line: String,
        milliseconds: u64,
        baked: bool,
    },

    /// The first model failed to load, or the app ended with an error, as
    /// its line says.
    Failed(String),

    /// A fatal signal ended the app, as the signal's line says.
    Died(String),

    /// None of those came before the run stopped waiting.
    TimedOut,
}

impl StartOutcome {
    /// The outcome `line` reports, if any, for the app's process `pid`.
    pub fn of(line: &LogLine, pid: Option<u32>) -> Option<Self> {
        if line.message.contains("Fatal signal") && pid == Some(line.pid) {
            return Some(StartOutcome::Died(line.message.clone()));
        }

        if line.tag != TAG {
            return None;
        }

        if line.level == 'E' && line.module.as_deref() == Some(MAIN) {
            return Some(StartOutcome::Failed(line.message.clone()));
        }

        // A model's line reads `models <n> of <count> <path>: <report>`.
        let model = line.message.strip_prefix("models ")?;
        let (place, report) = model.split_once(": ")?;

        if !place.contains(" of ") {
            return None;
        }

        let Some(loaded) = report.strip_prefix("loaded in ") else {
            return Some(StartOutcome::Failed(line.message.clone()));
        };

        let (milliseconds, _) = loaded.split_once(" ms")?;

        Some(StartOutcome::Landed {
            line: line.message.clone(),
            milliseconds: milliseconds.parse().ok()?,
            baked: report.contains("from its baked file"),
        })
    }
}

impl Display for StartOutcome {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            StartOutcome::Landed {
                milliseconds,
                baked: true,
                ..
            } => write!(f, "landed in {milliseconds} ms from its baked file"),

            StartOutcome::Landed { milliseconds, .. } => {
                write!(f, "landed in {milliseconds} ms, built")
            }

            StartOutcome::Failed(line) => write!(f, "failed: {line}"),
            StartOutcome::Died(line) => write!(f, "died: {line}"),
            StartOutcome::TimedOut => write!(f, "timed out"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(level: char, tag: &str, module: Option<&str>, message: &str) -> LogLine {
        LogLine {
            time: 0.0,
            pid: 7,
            level,
            tag: tag.to_owned(),
            module: module.map(str::to_owned),
            message: message.to_owned(),
        }
    }

    #[test]
    fn a_landing_reads_its_time_and_its_bake() {
        let message = "models 36 of 36 valley-5km/valley-5km.voxjz: loaded in 4762 ms, its tiles \
                       in 576 ms, from its baked file";

        assert_eq!(
            StartOutcome::of(&line('I', TAG, None, message), Some(7)),
            Some(StartOutcome::Landed {
                line: message.to_owned(),
                milliseconds: 4762,
                baked: true,
            })
        );

        let built = "models 1 of 2 tree.voxj: loaded in 812 ms, its tiles in 90 ms";

        assert!(matches!(
            StartOutcome::of(&line('I', TAG, None, built), Some(7)),
            Some(StartOutcome::Landed {
                milliseconds: 812,
                baked: false,
                ..
            })
        ));
    }

    #[test]
    fn a_load_that_failed_is_a_failure() {
        let message = "models 1 of 2 tree.voxj: the model at tree.voxj gave no scene: bad";

        assert_eq!(
            StartOutcome::of(&line('I', TAG, None, message), Some(7)),
            Some(StartOutcome::Failed(message.to_owned()))
        );
    }

    #[test]
    fn the_app_ending_with_an_error_is_a_failure() {
        let error = line('E', TAG, Some(MAIN), "\"chair\" is not a stand pin");

        assert_eq!(
            StartOutcome::of(&error, None),
            Some(StartOutcome::Failed(
                "\"chair\" is not a stand pin".to_owned()
            ))
        );
    }

    #[test]
    fn a_fatal_signal_in_the_app_kills_it() {
        let signal = line('F', "libc", None, "Fatal signal 11 (SIGSEGV), code 1");

        assert_eq!(
            StartOutcome::of(&signal, Some(7)),
            Some(StartOutcome::Died(
                "Fatal signal 11 (SIGSEGV), code 1".to_owned()
            ))
        );

        assert_eq!(StartOutcome::of(&signal, Some(8)), None);
    }

    #[test]
    fn other_lines_report_nothing() {
        for message in [
            "models 36 under models",
            "pin: table",
            "budget: 9.4 ms on the GPU",
        ] {
            assert_eq!(
                StartOutcome::of(&line('I', TAG, None, message), Some(7)),
                None
            );
        }
    }
}
