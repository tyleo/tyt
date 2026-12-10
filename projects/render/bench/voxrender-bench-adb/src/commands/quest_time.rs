use crate::{
    AppLog, Dependencies, Error, OffFaceRun, PropertySetting, Result, StandReport, StartOutcome,
    TAG,
};
use clap::Parser;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// The seconds a pin's frames take to settle: the app times its GPU in
/// windows of 600 frames, at 90 a second.
const SETTLE: f64 = 7.0;

/// The most time the app takes to log a new pin.
const PIN_WAIT: Duration = Duration::from_secs(10);

/// Times the gallery's view at each pin with the headset off the face.
///
/// The run holds the headset awake, starts the app under the properties,
/// and waits for its first model. Each pin then holds the view in turn.
/// From each pin's frames once they settle, the run prints the app's GPU
/// times, the budget's lines, the runtime's frame rates, and the app's
/// memory. The run refuses while the headset is out of standby, as when
/// someone wears it. It ends with the app stopped, its properties cleared,
/// and the headset left to sleep.
#[derive(Clone, Debug, Parser)]
#[command(name = "time")]
pub struct QuestTime {
    /// The pins, as the app's `pin` property takes them. An empty pin leaves
    /// the view under the headset's pose.
    #[arg(value_name = "pin", required = true)]
    pub pins: Vec<String>,

    /// The seconds each pin holds, over the 7 its frames take to settle.
    #[arg(value_name = "seconds", long, default_value_t = 20.0)]
    pub seconds: f64,

    /// A property the app starts under, after `debug.voxrenderbench.`.
    #[arg(value_name = "name=value", long = "property")]
    pub properties: Vec<PropertySetting>,

    /// An APK to install before the start.
    #[arg(value_name = "apk", long)]
    pub apk: Option<PathBuf>,

    /// The seconds the first model may take to land.
    #[arg(value_name = "seconds", long, default_value_t = 180)]
    pub timeout: u64,
}

impl QuestTime {
    /// Runs the pins and prints what each pin's frames took.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        if !self.seconds.is_finite() || self.seconds <= SETTLE {
            return Err(Error::Seconds {
                seconds: self.seconds,
            });
        }

        // The first check takes Ctrl-C over before the run touches the
        // headset.
        dependencies.interrupted()?;

        let run = OffFaceRun::begin(&dependencies)?;

        if let Some(apk) = &self.apk {
            run.install(apk)?;
        }

        for setting in &self.properties {
            run.set(&setting.name, &setting.value)?;
        }

        let mut log = AppLog::new(&dependencies, run.start()?, false);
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

        let mut held = "";

        for pin in &self.pins {
            let report = hold(&run, &mut log, pin, held, self.seconds)?;

            dependencies
                .write_stdout(format!("pin {pin:?} for {} s\n{report}", self.seconds).as_bytes())?;

            held = pin;
        }

        drop(log);

        let state = run.end()?;

        dependencies.write_stdout(format!("headset: {state}\n").as_bytes())
    }
}

/// Holds `pin` for `seconds` after `held`, the pin before it, and reports
/// the frames once they settle. Errors if the app ends.
fn hold<D: Dependencies>(
    run: &OffFaceRun<'_, D>,
    log: &mut AppLog<'_, D>,
    pin: &str,
    held: &str,
    seconds: f64,
) -> Result<StandReport> {
    run.set("pin", pin)?;

    // The app logs a pin only where the property's text changes.
    let start = if pin.trim() == held.trim() {
        log.latest()
    } else {
        pinned(log, pin)?
    };

    let mut report = StandReport::default();
    let until = Instant::now() + Duration::from_secs_f64(seconds);

    while let Some(line) = log.next(until)? {
        if let Some(StartOutcome::Failed(line) | StartOutcome::Died(line)) =
            StartOutcome::of(&line, log.pid())
        {
            return Err(Error::App { line });
        }

        if line.time >= start + SETTLE {
            report.take(&line);
        }
    }

    report.memory = log.memory();

    Ok(report)
}

/// The device's time at the app's line for `pin`. Errors if the app ends or
/// logs no pin in time.
fn pinned<D: Dependencies>(log: &mut AppLog<'_, D>, pin: &str) -> Result<f64> {
    let deadline = Instant::now() + PIN_WAIT;

    while let Some(line) = log.next(deadline)? {
        if let Some(StartOutcome::Failed(line) | StartOutcome::Died(line)) =
            StartOutcome::of(&line, log.pid())
        {
            return Err(Error::App { line });
        }

        if line.tag == TAG && line.message.starts_with("pin: ") {
            return Ok(line.time);
        }
    }

    Err(Error::Pin {
        pin: pin.to_owned(),
    })
}
