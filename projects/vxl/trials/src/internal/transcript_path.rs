use crate::{
    Result, RoundDirs, dependencies::Dependencies, home_dir, read_json, slot_project_dir,
    trial_error,
};
use serde_json::Value;
use std::{path::PathBuf, time::SystemTime};

/// The transcript of `run`.
///
/// An archived round reads the copy `trials archive` kept beside the run's
/// record. The live round reads the session file `result.json` names in Claude
/// Code's project folder for the run's slot. While the run is still going,
/// `result.json` is empty or missing, and the live round reads that folder's
/// newest transcript. Errors when the transcript the round calls for is
/// missing or `result.json` names no session.
pub fn transcript_path(
    dependencies: &impl Dependencies,
    dirs: &RoundDirs,
    run: &str,
) -> Result<PathBuf> {
    let deps = dependencies;
    let record = dirs.runs_dir().join(run);

    if dirs.round.is_some() {
        let archived = record.join("session.jsonl");

        if deps.stat(&archived)?.is_none() {
            return Err(trial_error(format!(
                "no transcript at {}",
                archived.display()
            )));
        }

        return Ok(archived);
    }

    let project = slot_project_dir(&home_dir(deps)?, &dirs.slot_dir(run));
    let result_path = record.join("result.json");
    let finished = deps.stat(&result_path)?.is_some_and(|stat| stat.len > 0);

    if finished {
        let result: Value = read_json(deps, &result_path)?;
        let Some(Value::String(id)) = result.get("session_id") else {
            return Err(trial_error(format!(
                "{} names no session_id",
                result_path.display()
            )));
        };
        let path = project.join(format!("{id}.jsonl"));

        if deps.stat(&path)?.is_none() {
            return Err(trial_error(format!(
                "{} names session {id}, but {} is missing",
                result_path.display(),
                path.display()
            )));
        }

        return Ok(path);
    }

    let mut newest: Option<(SystemTime, PathBuf)> = None;

    if deps.stat(&project)?.is_some_and(|stat| stat.is_dir) {
        for name in deps.list_dir(&project)? {
            if !name.ends_with(".jsonl") {
                continue;
            }

            let path = project.join(&name);
            let stat = deps.stat(&path)?.expect("a listed transcript exists");

            if newest
                .as_ref()
                .is_none_or(|(time, _)| stat.modified >= *time)
            {
                newest = Some((stat.modified, path));
            }
        }
    }

    newest.map(|(_, path)| path).ok_or_else(|| {
        trial_error(format!(
            "{run} has no transcript yet in {}",
            project.display()
        ))
    })
}
