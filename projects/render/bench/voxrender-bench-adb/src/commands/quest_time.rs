use crate::{
    AppLog, Dependencies, Error, LogLine, OffFaceRun, Result, StandReport, StartOutcome, TAG,
};
use clap::Parser;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// The seconds a stand's frames take to settle: the app times its GPU in
/// windows of 600 frames, at 90 a second.
const SETTLE: f64 = 7.0;

/// The most time past a stand's seconds the app takes to log the next
/// stand.
const PLACE_WAIT: Duration = Duration::from_secs(10);

/// Times the gallery's view at each stand with the headset off the face.
///
/// The run holds the headset awake, pushes the bench config the working
/// directory's `.voxbenchconfig` layers hold, and starts the app with its
/// line and a pinned place for each stand. Each stand then holds the view
/// in turn once the first model lands. From each stand's frames once they
/// settle, the run prints the app's GPU times, the budget's lines, the
/// runtime's frame rates, and the app's memory. The run refuses while the
/// headset is out of standby, as when someone wears it. It ends with the
/// app stopped, the config removed, and the headset left to sleep.
#[derive(Clone, Debug, Parser)]
#[command(name = "time")]
pub struct QuestTime {
    /// The stands, as the app's `--place` takes them: a stand's name,
    /// `table`, or a stand's numbers.
    #[arg(value_name = "stand", required = true)]
    pub stands: Vec<String>,

    /// The app's command line, ahead of the places the stands add.
    #[arg(value_name = "line", long, default_value = "gallery")]
    pub args: String,

    /// The seconds each stand holds, over the 7 its frames take to settle.
    #[arg(value_name = "seconds", long, default_value_t = 20.0)]
    pub seconds: f64,

    /// An APK to install before the start.
    #[arg(value_name = "apk", long)]
    pub apk: Option<PathBuf>,

    /// The seconds the first model may take to land.
    #[arg(value_name = "seconds", long, default_value_t = 180)]
    pub timeout: u64,
}

impl QuestTime {
    /// Runs the stands and prints what each stand's frames took.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        if !self.seconds.is_finite() || self.seconds <= SETTLE {
            return Err(Error::Seconds {
                seconds: self.seconds,
            });
        }

        let config = dependencies.bench_config()?.file_layer();

        // The first check takes Ctrl-C over before the run touches the
        // headset.
        dependencies.interrupted()?;

        let run = OffFaceRun::begin(&dependencies)?;

        if let Some(apk) = &self.apk {
            run.install(apk)?;
        }

        if let Some(config) = &config {
            run.push_config(config)?;
        }

        let mut log = AppLog::new(&dependencies, run.start(&self.line())?, false);
        let deadline = Instant::now() + Duration::from_secs(self.timeout);

        match log.outcome(deadline)? {
            StartOutcome::Landed { line, .. } => {
                dependencies.write_stdout(format!("{line}\n").as_bytes())?;
            }

            StartOutcome::Failed(line) | StartOutcome::Died(line) => {
                return Err(Error::App { line });
            }

            StartOutcome::TimedOut => {
                return Err(Error::Landing {
                    seconds: self.timeout,
                });
            }
        }

        let mut start = placed(&mut log, Instant::now() + PLACE_WAIT, &self.stands[0])?;

        for (index, stand) in self.stands.iter().enumerate() {
            let next = self.stands.get(index + 1);
            let (report, next_start) = hold(&mut log, start, self.seconds, next)?;

            dependencies.write_stdout(
                format!("place {stand:?} for {} s\n{report}", self.seconds).as_bytes(),
            )?;

            if let Some(next_start) = next_start {
                start = next_start;
            }
        }

        drop(log);

        let state = run.end()?;

        dependencies.write_stdout(format!("headset: {state}\n").as_bytes())
    }

    /// The app's line with a pinned place for each stand, which steps
    /// through them at the run's seconds.
    fn line(&self) -> String {
        let mut line = self.args.clone();

        for stand in &self.stands {
            line += &format!(" --place \"{stand}\"");
        }

        if self.stands.len() > 1 {
            line += &format!(" --place-seconds {}", self.seconds);
        }

        line + " --pin"
    }
}

/// Reads the frames of a stand that took its place at `start`, the device's
/// time, for `seconds`, and reports them once they settle. Returns the
/// device's time at the place of `next`, the stand after it, if any.
/// Errors if the app ends or logs no place for `next` in time.
fn hold<D: Dependencies>(
    log: &mut AppLog<'_, D>,
    start: f64,
    seconds: f64,
    next: Option<&String>,
) -> Result<(StandReport, Option<f64>)> {
    let mut report = StandReport::default();
    let deadline = Instant::now() + Duration::from_secs_f64(seconds) + PLACE_WAIT;

    while let Some(line) = log.next(deadline)? {
        if let Some(StartOutcome::Failed(line) | StartOutcome::Died(line)) =
            StartOutcome::of(&line, log.pid())
        {
            return Err(Error::App { line });
        }

        if next.is_some() && places(&line) {
            report.memory = log.memory();

            return Ok((report, Some(line.time)));
        }

        if line.time >= start + seconds {
            if next.is_none() {
                break;
            }
        } else if line.time >= start + SETTLE {
            report.take(&line);
        }
    }

    if let Some(next) = next {
        return Err(Error::Place {
            stand: next.clone(),
        });
    }

    report.memory = log.memory();

    Ok((report, None))
}

/// The device's time at the app's first place, which is for `stand`.
/// Errors if the app ends or logs no place before `deadline`.
fn placed<D: Dependencies>(log: &mut AppLog<'_, D>, deadline: Instant, stand: &str) -> Result<f64> {
    while let Some(line) = log.next(deadline)? {
        if let Some(StartOutcome::Failed(line) | StartOutcome::Died(line)) =
            StartOutcome::of(&line, log.pid())
        {
            return Err(Error::App { line });
        }

        if places(&line) {
            return Ok(line.time);
        }
    }

    Err(Error::Place {
        stand: stand.to_owned(),
    })
}

/// Whether `line` is the app's line for a stand taking its place.
fn places(line: &LogLine) -> bool {
    line.tag == TAG && line.message.starts_with("place ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run of `stands` under `args`.
    fn time(args: &str, stands: &[&str]) -> QuestTime {
        QuestTime {
            stands: stands.iter().map(|stand| (*stand).to_owned()).collect(),
            args: args.to_owned(),
            seconds: 20.0,
            apk: None,
            timeout: 180,
        }
    }

    #[test]
    fn the_stands_step_at_the_seconds_and_pin_the_view() {
        assert_eq!(
            time(
                "gallery --profile quest-ab-timing",
                &["table", "1 2 3 0 10 1"]
            )
            .line(),
            "gallery --profile quest-ab-timing --place \"table\" --place \"1 2 3 0 10 1\" \
             --place-seconds 20 --pin"
        );
    }

    #[test]
    fn one_stand_takes_no_seconds() {
        assert_eq!(
            time("gallery", &["high"]).line(),
            "gallery --place \"high\" --pin"
        );
    }
}
