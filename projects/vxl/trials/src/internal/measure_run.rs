use crate::{
    METRIC_NAMES, Result, RoundDirs, TranscriptTally, dependencies::Dependencies, json_field,
    open_checks, read_json, transcript_path, trial_error,
};
use std::collections::HashMap;

/// The process metrics of the run `run` of the round in `dirs`, by the keys of
/// [`METRIC_NAMES`].
pub fn measure_run(
    dependencies: &impl Dependencies,
    dirs: &RoundDirs,
    run: &str,
) -> Result<HashMap<&'static str, f64>> {
    let deps = dependencies;
    let record = dirs.runs_dir().join(run);
    let slot = dirs.slot_dir(run);
    let result_path = record.join("result.json");
    let result = read_json(deps, &result_path)?;
    let context = result_path.display().to_string();
    let number = |key: &str| -> Result<f64> {
        json_field(&result, key, &context)?
            .as_f64()
            .ok_or_else(|| trial_error(format!("{context} holds no number {key}")))
    };
    let transcript = transcript_path(deps, dirs, run)?;
    let tally =
        TranscriptTally::from_lines(&String::from_utf8_lossy(&deps.read_file(&transcript)?))?;
    let commands = tally.commands();
    let vxl = tally.vxl_calls();
    let vxl_errors: Vec<&&str> = vxl
        .iter()
        .filter(|id| tally.failed.contains(**id))
        .collect();
    let build_errors = vxl_errors
        .iter()
        .filter(|id| commands[***id].contains("sdf-doc build"))
        .count();

    let passes = record.join("passes");
    let mut snapshots = if deps.stat(&passes)?.is_some_and(|stat| stat.is_dir) {
        deps.list_dir(&passes)?
    } else {
        Vec::new()
    };
    snapshots.sort();
    let mut checks = 0;

    if let Some(last) = snapshots.last() {
        let last = passes.join(last);

        for name in deps.list_dir(&last)? {
            if name.ends_with("-report.txt") {
                checks += open_checks(&String::from_utf8_lossy(&deps.read_file(&last.join(name))?));
            }
        }
    }

    let mut stale = false;

    for name in deps.list_dir(&slot)? {
        let Some(model) = name.strip_suffix(".ts") else {
            continue;
        };

        if let (Some(script), Some(render)) = (
            deps.stat(&slot.join(&name))?,
            deps.stat(&slot.join(format!("{model}.png")))?,
        ) && script.modified > render.modified
        {
            stale = true;
        }
    }

    let reads = tally.skill_reads();
    let values = [
        number("total_cost_usd")?,
        number("duration_ms")? / 60000.0,
        number("num_turns")?,
        snapshots.len() as f64,
        vxl.len() as f64,
        vxl_errors.len() as f64,
        build_errors as f64,
        tally.failed.len() as f64,
        checks as f64,
        f64::from(u8::from(stale)),
        tally.peak_context / 1000.0,
        tally.compactions as f64,
        reads as f64,
    ];

    Ok(METRIC_NAMES
        .iter()
        .map(|(key, _)| *key)
        .zip(values)
        .collect())
}
