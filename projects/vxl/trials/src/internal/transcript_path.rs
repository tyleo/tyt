use crate::{
    Result, RoundDirs, dependencies::Dependencies, home_dir, read_json, slot_project_dir,
    trial_error,
};
use serde_json::Value;
use std::{path::PathBuf, time::SystemTime};

/// The transcript of `run`: the copy an archived round keeps, else the one in
/// Claude Code's project folder for the run's slot named by `result.json`,
/// else that folder's newest transcript.
pub fn transcript_path(
    dependencies: &impl Dependencies,
    dirs: &RoundDirs,
    run: &str,
) -> Result<PathBuf> {
    let deps = dependencies;
    let record = dirs.runs_dir().join(run);
    let archived = record.join("session.jsonl");

    if deps.stat(&archived)?.is_some() {
        return Ok(archived);
    }

    let project = slot_project_dir(&home_dir(deps)?, &dirs.root.join(run));
    let session_id = read_json(deps, &record.join("result.json"))
        .ok()
        .and_then(|result| match result.get("session_id") {
            Some(Value::String(id)) => Some(id.clone()),

            _ => None,
        });

    if let Some(id) = session_id {
        let path = project.join(format!("{id}.jsonl"));

        if deps.stat(&path)?.is_some() {
            return Ok(path);
        }
    }

    let mut newest: Option<(SystemTime, PathBuf)> = None;

    if deps.stat(&project)?.is_some_and(|stat| stat.is_dir) {
        for name in deps.list_dir(&project)? {
            if !name.ends_with(".jsonl") {
                continue;
            }

            let path = project.join(&name);
            let Some(stat) = deps.stat(&path)? else {
                continue;
            };

            if newest
                .as_ref()
                .is_none_or(|(time, _)| stat.modified >= *time)
            {
                newest = Some((stat.modified, path));
            }
        }
    }

    newest
        .map(|(_, path)| path)
        .ok_or_else(|| trial_error(format!("no transcript for {run}")))
}
