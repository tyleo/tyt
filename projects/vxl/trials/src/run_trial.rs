use crate::{
    Result,
    dependencies::{Dependencies, SessionCommand},
    find_prompt, harness_dir, json_field, load_prompts, read_json, trial_error, trials_root,
    utc_stamp,
};
use std::{ffi::OsString, time::Duration};

/// Variables a parent Claude Code session sets that would mark the trial as
/// nested.
const PARENT_VARIABLES: [&str; 11] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
    "AI_AGENT",
];

/// Runs one trial headless in its slot and records the run in `_runs/<run>`.
/// The model and effort come from the run's arm in `_runs/round.json`. The
/// run puts its arm's vxl first on `PATH` and stops after two hours.
pub fn run_trial(dependencies: &impl Dependencies, run: &str) -> Result<()> {
    let deps = dependencies;
    let root = trials_root(deps)?;
    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let run = run.to_string();
    let prompt = find_prompt(&prompts, run.strip_suffix("-2").unwrap_or(&run))
        .map_err(|_| trial_error(format!("no prompt for {run}")))?;
    let slot = root.join(&run);

    if deps.stat(&slot.join(".claude"))?.is_none() {
        return Err(trial_error(format!(
            "no slot for {run}; run `tyt vxl dev trials setup`"
        )));
    }

    let arm = if run.ends_with("-2") { "2" } else { "1" };
    let bin = root.join(format!("_harness/arm-{arm}/bin"));

    if !deps
        .stat(&bin.join("vxl"))?
        .is_some_and(|stat| stat.is_executable)
    {
        return Err(trial_error(format!(
            "no vxl at {}; run `tyt vxl dev trials setup`",
            bin.display()
        )));
    }

    let round = read_json(deps, &root.join("_runs/round.json"))?;
    let missing = || {
        trial_error(format!(
            "round.json holds no model and effort for arm {arm}; run `tyt vxl dev trials setup`"
        ))
    };
    let arm_record = json_field(&round, "arms", "round.json")
        .ok()
        .and_then(|arms| arms.get(arm))
        .ok_or_else(missing)?;
    let (Some(model), Some(effort)) = (
        arm_record.get("model").and_then(|v| v.as_str()),
        arm_record.get("effort").and_then(|v| v.as_str()),
    ) else {
        return Err(missing());
    };

    let out = root.join("_runs").join(&run);
    deps.create_dir_all(&out)?;

    for name in ["exit", "finished", "passes", "voxelized", "voxelizes"] {
        deps.remove_all(&out.join(name))?;
    }

    deps.write_file(
        &out.join("prompt.txt"),
        format!("{}\n", prompt.prompt).as_bytes(),
    )?;
    deps.write_file(
        &out.join("started"),
        format!("{}\n", utc_stamp(deps.now())).as_bytes(),
    )?;
    deps.touch(&out.join("snapshot-marker"))?;
    deps.touch(&out.join("call-marker"))?;

    let code = deps.run_session(&SessionCommand {
        program: "claude".into(),
        args: [
            "-p",
            "--model",
            model,
            "--effort",
            effort,
            "--output-format",
            "json",
        ]
        .into_iter()
        .map(OsString::from)
        .collect(),
        dir: slot,
        env_remove: PARENT_VARIABLES
            .iter()
            .map(|name| name.to_string())
            .collect(),
        path_prefix: bin,
        stdin: out.join("prompt.txt"),
        stdout: out.join("result.json"),
        stderr: out.join("stderr.log"),
        timeout: Duration::from_secs(7200),
    })?;

    deps.write_file(
        &out.join("finished"),
        format!("{}\n", utc_stamp(deps.now())).as_bytes(),
    )?;
    deps.write_file(&out.join("exit"), format!("{code}\n").as_bytes())?;

    Ok(())
}
