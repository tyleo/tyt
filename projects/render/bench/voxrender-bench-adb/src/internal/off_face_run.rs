use crate::{
    ACTIVITY, Dependencies, Error, LineStream, MODELS, PACKAGE, PROPERTIES, Result, adb_shell,
    quoted,
};
use std::{path::Path, time::Duration};

/// The suffix a hidden baked file takes.
const HIDDEN: &str = ".hidden";

/// The power manager's state while the headset sits unworn and asleep.
const STANDBY: &str = "STANDBY";

/// The checks an ending run makes for standby.
const STANDBY_CHECKS: u32 = 60;

/// The time between two checks for standby.
const STANDBY_GAP: Duration = Duration::from_secs(2);

/// A run of the app with the headset held awake off the face. A run that
/// ends, or drops part way, stops the app, clears the app's properties,
/// shows the baked files it hid, and lets the headset sleep.
pub struct OffFaceRun<'a, D: Dependencies> {
    dependencies: &'a D,

    /// The baked files the run hid, by path on the headset.
    hidden: Vec<String>,

    ended: bool,
}

impl<'a, D: Dependencies> OffFaceRun<'a, D> {
    /// Holds the headset awake off the face, stops the app, and clears its
    /// properties. Errors unless the headset is in standby or a run already
    /// holds it awake, and if a run before left baked files hidden.
    pub fn begin(dependencies: &'a D) -> Result<Self> {
        let state = power_state(dependencies)?;
        let held = adb_shell(dependencies, &["getprop", "debug.oculus.guardian_pause"])?;

        if state != STANDBY && held.trim() != "1" {
            return Err(Error::Worn { state });
        }

        let paths = bakes(dependencies, &format!("*.bake{HIDDEN}"))?;

        if !paths.is_empty() {
            return Err(Error::HiddenBakes { paths });
        }

        let run = OffFaceRun {
            dependencies,
            hidden: Vec::new(),
            ended: false,
        };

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

        run.stop_app()?;
        run.clear_properties()?;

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

    /// Sets the app's property `name`, the part after
    /// `debug.voxrenderbench.`, to `value`.
    pub fn set(&self, name: &str, value: &str) -> Result<()> {
        let name = format!("{PROPERTIES}{name}");

        adb_shell(self.dependencies, &["setprop", &name, &quoted(value)?])?;

        Ok(())
    }

    /// Hides the baked files under the app's models until the run ends.
    pub fn hide_bakes(&mut self) -> Result<()> {
        for path in bakes(self.dependencies, "*.bake")? {
            let hidden = format!("{path}{HIDDEN}");

            adb_shell(
                self.dependencies,
                &["mv", &quoted(&path)?, &quoted(&hidden)?],
            )?;

            self.hidden.push(path);
        }

        Ok(())
    }

    /// Stops the app, clears the device's log, and starts the app. Returns
    /// the log from the start on.
    pub fn start(&self) -> Result<LineStream> {
        self.stop_app()?;
        self.dependencies.output("adb", &["logcat", "-c"])?;

        let log = (self.dependencies).stream("adb", &["logcat", "-v", "epoch"])?;

        adb_shell(self.dependencies, &["am", "start", "-n", ACTIVITY])?;

        Ok(log)
    }

    /// Ends the run and waits for the headset to reach standby. Returns the
    /// power manager's state as the wait ended.
    pub fn end(mut self) -> Result<String> {
        self.restore()?;

        for _ in 1..STANDBY_CHECKS {
            let state = power_state(self.dependencies)?;

            if state == STANDBY {
                return Ok(state);
            }

            self.dependencies.sleep(STANDBY_GAP);
        }

        power_state(self.dependencies)
    }

    fn stop_app(&self) -> Result<()> {
        adb_shell(self.dependencies, &["am", "force-stop", PACKAGE])?;

        Ok(())
    }

    /// Empties each of the app's properties that holds a value.
    fn clear_properties(&self) -> Result<()> {
        for line in adb_shell(self.dependencies, &["getprop"])?.lines() {
            let Some((name, value)) = line.split_once("]: [") else {
                continue;
            };

            let Some(name) = name
                .strip_prefix('[')
                .filter(|name| name.starts_with(PROPERTIES))
            else {
                continue;
            };

            if value != "]" {
                adb_shell(self.dependencies, &["setprop", name, "''"])?;
            }
        }

        Ok(())
    }

    /// Returns the hidden baked files to their places.
    fn show_bakes(&mut self) -> Result<()> {
        while let Some(path) = self.hidden.last() {
            let hidden = format!("{path}{HIDDEN}");

            adb_shell(
                self.dependencies,
                &["mv", &quoted(&hidden)?, &quoted(path)?],
            )?;

            self.hidden.pop();
        }

        Ok(())
    }

    /// Stops the app, clears its properties, shows the hidden baked files,
    /// and lets the headset sleep. Tries each step, and returns the first
    /// error.
    fn restore(&mut self) -> Result<()> {
        self.ended = true;

        let steps = [
            self.stop_app(),
            self.clear_properties(),
            self.show_bakes(),
            adb_shell(
                self.dependencies,
                &["setprop", "debug.oculus.guardian_pause", "0"],
            )
            .map(drop),
            adb_shell(
                self.dependencies,
                &[
                    "am",
                    "broadcast",
                    "-a",
                    "com.oculus.vrpowermanager.automation_disable",
                ],
            )
            .map(drop),
        ];

        steps.into_iter().collect()
    }
}

impl<D: Dependencies> Drop for OffFaceRun<'_, D> {
    fn drop(&mut self) {
        // The error that stopped the run is the one to report, so a failed
        // step here goes unreported.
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

/// The paths of the files under the app's models whose names match
/// `pattern`.
fn bakes(dependencies: &impl Dependencies, pattern: &str) -> Result<Vec<String>> {
    let found = adb_shell(dependencies, &["find", MODELS, "-name", &quoted(pattern)?])?;

    Ok(found.lines().map(str::to_owned).collect())
}
