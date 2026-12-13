use crate::{AppLog, Dependencies, OffFaceRun, Result, StartOutcome};
use clap::{ArgAction, Parser};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// The time a start's log runs on after its outcome: a crash dump's lines
/// trail its signal, and a landing's first frames follow it.
const TRAIL: Duration = Duration::from_secs(3);

/// Starts the app over and over with the headset off the face, and reports
/// how each start ends.
///
/// Each start waits for the first model to land or fail, or for the app to
/// die. The run prints the load's time, the most memory the app held, and
/// the error lines its process wrote, then a tally of the starts. Each
/// start takes the bench config the working directory's `.voxbenchconfig`
/// layers hold. The run refuses while the headset is out of standby, as
/// when someone wears it. It ends with the app stopped, the config
/// removed, the baked files back in place, and the headset left to sleep.
#[derive(Clone, Debug, Parser)]
#[command(name = "starts")]
pub struct QuestStarts {
    /// The starts to make.
    #[arg(value_name = "count", long, default_value_t = 10)]
    pub count: u32,

    /// Whether the models load from their baked files. At false, the run
    /// hides the baked files under the app's models until it ends.
    #[arg(
        value_name = "baked",
        long,
        default_value_t = true,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub baked: bool,

    /// The app's command line.
    #[arg(value_name = "line", long, default_value = "gallery")]
    pub args: String,

    /// An APK to install before the first start.
    #[arg(value_name = "apk", long)]
    pub apk: Option<PathBuf>,

    /// The seconds each start's first model may take to land.
    #[arg(value_name = "seconds", long, default_value_t = 180)]
    pub timeout: u64,

    /// A directory for each start's whole log, as `start-<n>.log`.
    #[arg(value_name = "dir", long)]
    pub log_dir: Option<PathBuf>,
}

impl QuestStarts {
    /// Makes the starts and prints how each ended.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        // The first check takes Ctrl-C over before the run touches the
        // headset.
        dependencies.interrupted()?;

        if let Some(dir) = &self.log_dir {
            dependencies.create_dir_all(dir)?;
        }

        let config = dependencies.bench_config()?.file_layer();

        let run = OffFaceRun::begin(&dependencies)?;

        if let Some(apk) = &self.apk {
            run.install(apk)?;
        }

        if let Some(config) = &config {
            run.push_config(config)?;
        }

        if !self.baked {
            run.hide_bakes()?;
        }

        let mut outcomes = Vec::new();

        for start in 1..=self.count {
            let mut log = AppLog::new(
                &dependencies,
                run.start(&self.args)?,
                self.log_dir.is_some(),
            );
            let outcome = log.outcome(Instant::now() + Duration::from_secs(self.timeout))?;
            let trail = Instant::now() + TRAIL;

            while log.next(trail)?.is_some() {}

            let mut line = format!("start {start}: {outcome}");

            if let Some(most) = log.most() {
                line += &format!(
                    "; gpu most {} MB, resident most {} MB",
                    most.gpu, most.resident
                );
            }

            if !log.errors().is_empty() {
                let errors: Vec<_> = (log.errors().iter())
                    .map(|(tag, count)| format!("{tag} {count}"))
                    .collect();

                line += &format!("; error lines {}", errors.join(", "));
            }

            dependencies.write_stdout(format!("{line}\n").as_bytes())?;

            if let (Some(dir), Some(kept)) = (&self.log_dir, log.into_kept()) {
                let path = dir.join(format!("start-{start}.log"));

                dependencies.write(&path, (kept.join("\n") + "\n").as_bytes())?;
            }

            outcomes.push(outcome);
        }

        dependencies.write_stdout(format!("{}\n", tally(&outcomes)).as_bytes())?;

        let state = run.end()?;

        dependencies.write_stdout(format!("headset: {state}\n").as_bytes())
    }
}

/// How many of `outcomes` ended each way, and the spread of the loads'
/// times.
fn tally(outcomes: &[StartOutcome]) -> String {
    let mut loads: Vec<_> = (outcomes.iter())
        .filter_map(|outcome| match outcome {
            StartOutcome::Landed { milliseconds, .. } => Some(*milliseconds),
            _ => None,
        })
        .collect();

    let count = |pick: fn(&StartOutcome) -> bool| outcomes.iter().filter(|&o| pick(o)).count();

    let mut tally = format!(
        "{} starts: {} landed, {} failed, {} died, {} timed out",
        outcomes.len(),
        loads.len(),
        count(|o| matches!(o, StartOutcome::Failed(_))),
        count(|o| matches!(o, StartOutcome::Died(_))),
        count(|o| matches!(o, StartOutcome::TimedOut)),
    );

    loads.sort_unstable();

    if let (Some(least), Some(most)) = (loads.first(), loads.last()) {
        let median = loads[(loads.len() - 1) / 2];

        tally += &format!("; loads {least} to {most} ms, median {median}");
    }

    tally
}

#[cfg(test)]
mod tests {
    use super::*;

    fn landed(milliseconds: u64) -> StartOutcome {
        StartOutcome::Landed {
            line: String::new(),
            milliseconds,
            baked: true,
        }
    }

    #[test]
    fn the_tally_counts_each_ending_and_spreads_the_loads() {
        let outcomes = [
            landed(4900),
            StartOutcome::Died("Fatal signal 11".to_owned()),
            landed(4650),
            landed(4762),
            StartOutcome::TimedOut,
        ];

        assert_eq!(
            tally(&outcomes),
            "5 starts: 3 landed, 0 failed, 1 died, 1 timed out; loads 4650 to 4900 ms, median \
             4762"
        );
    }

    #[test]
    fn a_tally_without_a_landing_has_no_loads() {
        assert_eq!(
            tally(&[StartOutcome::Failed("no".to_owned())]),
            "1 starts: 0 landed, 1 failed, 0 died, 0 timed out"
        );
    }
}
