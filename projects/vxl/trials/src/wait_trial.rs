use crate::{Result, count_passes, dependencies::Dependencies, trial_error, trials_root};
use std::time::Duration;

/// Waits up to nine minutes for a run to finish, then prints `done <exit code>`
/// or `running <minutes> min, <passes> passes`.
pub fn wait_trial(dependencies: &impl Dependencies, run: &str) -> Result<()> {
    let deps = dependencies;
    let out = trials_root(deps)?.join("_runs").join(run);
    let exit = out.join("exit");
    let end = deps.now() + Duration::from_secs(540);

    while deps.stat(&exit)?.is_none() && deps.now() < end {
        deps.sleep(Duration::from_secs(3));
    }

    let line = if deps.stat(&exit)?.is_some() {
        let code = String::from_utf8_lossy(&deps.read_file(&exit)?)
            .trim_end()
            .to_string();

        format!("done {code}\n")
    } else {
        let started = deps
            .stat(&out.join("started"))?
            .ok_or_else(|| trial_error(format!("{run} has not started")))?
            .modified;
        let minutes = deps
            .now()
            .duration_since(started)
            .map_err(|_| trial_error(format!("{run} starts in the future")))?
            .as_secs()
            / 60;
        let passes = count_passes(deps, &out.join("passes"))?;

        format!("running {minutes} min, {passes} passes\n")
    };

    Ok(deps.write_stdout(line.as_bytes())?)
}
