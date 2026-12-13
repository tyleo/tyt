use crate::{
    ACTIVITY, CONFIG, CONFIG_PUSH, Dependencies, Error, LineStream, MODELS, PACKAGE, Repeating,
    Result, adb_shell, quoted,
};
use std::{
    env,
    io::Error as IOError,
    path::Path,
    process,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use voxrender_bench_config::BenchLayer;

/// The headset shell's script that restores the headset, hides the baked
/// files, and watches a run.
const SCRIPT: &str = include_str!("off_face_run.sh");

/// The headset shell's command that streams the device's log until logcat
/// ends or adb's input closes, as when this process is killed. The watcher
/// on the input ends with logcat, since adb's input shares a socket with its
/// output and would hold the stream open.
const LOG: &str =
    "exec 3<&0; logcat -v epoch & l=$!; (read line <&3; kill $l) & w=$!; wait $l; kill $w";

/// The property that holds the lease of the run that holds the headset.
const LEASE: &str = "debug.voxrenderbench_adb.lease";

/// The time between two renewals of a run's lease.
const BEAT: Duration = Duration::from_secs(2);

/// The seconds a lease goes unrenewed before the watchdog restores the
/// headset.
const LAPSE: u64 = 10;

/// The most seconds past the lapse a watchdog takes to restore the headset
/// and clear the lease.
const GRACE: u64 = 20;

/// The checks a run makes for its watchdog's start.
const WATCHDOG_CHECKS: u32 = 25;

/// The time between two checks for the watchdog's start.
const WATCHDOG_GAP: Duration = Duration::from_millis(200);

/// The power manager's state while the headset sits unworn and asleep.
const STANDBY: &str = "STANDBY";

/// The checks a wait makes for standby.
const STANDBY_CHECKS: u32 = 60;

/// The time between two checks for standby.
const STANDBY_GAP: Duration = Duration::from_secs(2);

/// A run of the app with the headset held awake off the face. Ending or
/// dropping the run restores the headset, and so does a watchdog on the
/// headset once the run stops renewing its lease, as when its process is
/// killed.
pub struct OffFaceRun<'a, D: Dependencies> {
    dependencies: &'a D,

    /// The token the run's lease holds.
    token: String,

    /// The renewals of the run's lease, until the run ends.
    beat: Option<Repeating>,

    ended: bool,
}

impl<'a, D: Dependencies> OffFaceRun<'a, D> {
    /// Restores what a stopped run left, starts the watchdog, and holds the
    /// headset awake off the face. Errors while another run holds the
    /// headset, and unless the headset is in standby.
    pub fn begin(dependencies: &'a D) -> Result<Self> {
        let age = lease_age(dependencies)?;

        if age.is_some_and(|age| age <= LAPSE + GRACE) {
            return Err(Error::Held {
                seconds: LAPSE + GRACE,
            });
        }

        let paused = adb_shell(dependencies, &["getprop", "debug.oculus.guardian_pause"])?;

        // A lease past its grace outlived its watchdog, and a pause with no
        // lease outlived a run without one.
        let left = age.is_some() || paused.trim() == "1";

        // Nothing touches a headset that someone may wear, unless a run left
        // it held awake.
        if !left {
            let state = power_state(dependencies)?;

            if state != STANDBY {
                return Err(Error::Worn { state });
            }
        }

        script(dependencies, "restore", "")?;

        if left {
            let state = standby(dependencies)?;

            if state != STANDBY {
                return Err(Error::Worn { state });
            }
        }

        let token = token()?;
        let mut words = vec!["setsid".to_owned()];

        // The watchdog runs in a session of its own, apart from adb's.
        words.extend(script_words("watch", &token)?);
        words.extend(["<", "/dev/null", ">", "/dev/null", "2>&1", "&"].map(str::to_owned));
        adb_shell(dependencies, &strs(&words))?;
        watched(dependencies, &token)?;

        let mut run = OffFaceRun {
            dependencies,
            token,
            beat: None,
            ended: false,
        };

        // This renewal reports the failure that the repetition's renewals
        // leave unreported.
        script(dependencies, "beat", &run.token)?;

        let mut args = vec!["shell".to_owned()];

        args.extend(script_words("beat", &run.token)?);
        run.beat = Some(dependencies.repeat("adb", &strs(&args), BEAT)?);

        adb_shell(
            dependencies,
            &["setprop", "debug.oculus.guardian_pause", "1"],
        )?;

        adb_shell(
            dependencies,
            &[
                "am",
                "broadcast",
                "-a",
                "com.oculus.vrpowermanager.prox_close",
            ],
        )?;

        Ok(run)
    }

    /// Installs the APK at `apk`.
    pub fn install(&self, apk: &Path) -> Result<()> {
        let path = apk.to_str().ok_or_else(|| Error::Path {
            path: apk.to_owned(),
        })?;

        self.dependencies.output("adb", &["install", "-r", path])?;

        Ok(())
    }

    /// Pushes `layer` as the bench config the app reads.
    pub fn push_config(&self, layer: &BenchLayer) -> Result<()> {
        let local =
            env::temp_dir().join(format!("voxrender-bench-adb-{}.voxbenchconfig", self.token));

        let path = local.to_str().ok_or_else(|| Error::Path {
            path: local.clone(),
        })?;

        let config = serde_json::to_vec_pretty(layer).expect("a bench layer writes as JSON");

        self.dependencies.write(&local, &config)?;

        let pushed = (self.dependencies).output("adb", &["push", path, CONFIG_PUSH]);

        self.dependencies.remove_file(&local)?;
        pushed?;

        adb_shell(self.dependencies, &["mv", CONFIG_PUSH, CONFIG])?;

        Ok(())
    }

    /// Hides the baked files under the app's models until the run ends.
    pub fn hide_bakes(&self) -> Result<()> {
        script(self.dependencies, "hide", "")?;

        Ok(())
    }

    /// Stops the app, clears the device's log, and starts the app with
    /// `line` as its command line. Returns the log from the start on.
    /// Errors if `line` holds a single quote.
    pub fn start(&self, line: &str) -> Result<LineStream> {
        let line = quoted(line)?;

        self.stop_app()?;
        self.dependencies.output("adb", &["logcat", "-c"])?;

        let log = (self.dependencies).stream("adb", &["shell", LOG])?;

        adb_shell(
            self.dependencies,
            &["am", "start", "-n", ACTIVITY, "--es", "args", &line],
        )?;

        Ok(log)
    }

    /// Ends the run and waits for the headset to reach standby. Returns the
    /// power manager's state as the wait ended.
    pub fn end(mut self) -> Result<String> {
        self.restore()?;

        standby(self.dependencies)
    }

    fn stop_app(&self) -> Result<()> {
        adb_shell(self.dependencies, &["am", "force-stop", PACKAGE])?;

        Ok(())
    }

    /// Stops renewing the lease and restores the headset. A restore that
    /// fails keeps the lease, so the watchdog tries again once it lapses.
    fn restore(&mut self) -> Result<()> {
        self.ended = true;

        // Dropping the repetition waits out a renewal under way, so none
        // lands after the restore clears the lease.
        self.beat = None;

        script(self.dependencies, "restore", "")?;

        Ok(())
    }
}

impl<D: Dependencies> Drop for OffFaceRun<'_, D> {
    fn drop(&mut self) {
        // The error that stopped the run is the one to report, so a failed
        // restore here goes unreported.
        if !self.ended {
            let _ = self.restore();
        }
    }
}

/// The headset's power manager's state.
fn power_state(dependencies: &impl Dependencies) -> Result<String> {
    let report = adb_shell(dependencies, &["dumpsys", "vrpowermanager"])?;

    (report.lines())
        .find_map(|line| line.strip_prefix("State:"))
        .map(|state| state.trim().to_owned())
        .ok_or(Error::NoPowerState)
}

/// Waits for the headset to reach standby. Returns the power manager's
/// state as the wait ended.
fn standby(dependencies: &impl Dependencies) -> Result<String> {
    for _ in 1..STANDBY_CHECKS {
        let state = power_state(dependencies)?;

        if state == STANDBY {
            return Ok(state);
        }

        dependencies.sleep(STANDBY_GAP);
    }

    power_state(dependencies)
}

/// The seconds since the headset's lease was renewed, or `None` when no run
/// holds it.
fn lease_age(dependencies: &impl Dependencies) -> Result<Option<u64>> {
    let printed = script(dependencies, "age", "")?;
    let text = printed.trim();

    if text.is_empty() {
        return Ok(None);
    }

    let age = text.parse().map_err(|_| Error::Age {
        text: text.to_owned(),
    })?;

    Ok(Some(age))
}

/// Waits for the watchdog to take the lease for the run that holds `token`.
fn watched(dependencies: &impl Dependencies, token: &str) -> Result<()> {
    for _ in 0..WATCHDOG_CHECKS {
        let held = adb_shell(dependencies, &["getprop", LEASE])?;

        if held.split_whitespace().next() == Some(token) {
            return Ok(());
        }

        dependencies.sleep(WATCHDOG_GAP);
    }

    Err(Error::Watchdog)
}

/// A token no other run holds: this process's id and the time.
fn token() -> Result<String> {
    let since = (SystemTime::now().duration_since(UNIX_EPOCH)).map_err(IOError::other)?;

    Ok(format!("{}.{}", process::id(), since.as_nanos()))
}

/// Runs the script's `mode` in the headset's shell for the run that holds
/// `token`, and returns what it printed.
fn script(dependencies: &impl Dependencies, mode: &str, token: &str) -> Result<String> {
    let words = script_words(mode, token)?;

    adb_shell(dependencies, &strs(&words)).map_err(|error| match error {
        Error::Command { stderr, .. } => Error::Script {
            mode: mode.to_owned(),
            stderr,
        },

        error => error,
    })
}

/// The headset shell's words that run the script's `mode` for the run that
/// holds `token`.
fn script_words(mode: &str, token: &str) -> Result<Vec<String>> {
    let lapse = LAPSE.to_string();
    let mut words = vec![
        "sh".to_owned(),
        "-c".to_owned(),
        quoted(SCRIPT)?,
        "sh".to_owned(),
    ];

    for arg in [mode, PACKAGE, MODELS, CONFIG, LEASE, &lapse, token] {
        words.push(quoted(arg)?);
    }

    Ok(words)
}

/// `words` as the string slices a command takes.
fn strs(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_goes_between_single_quotes() {
        assert!(quoted(SCRIPT).is_ok());
    }
}
