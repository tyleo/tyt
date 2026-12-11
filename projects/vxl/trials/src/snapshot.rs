use crate::{Result, count_passes, dependencies::Dependencies, slot_entries, trial_error};
use serde_json::Value;
use std::path::PathBuf;

/// The slots' `PostToolUse` hook. After a Bash call that writes PNGs, it
/// copies the slot's new PNGs, SDF scripts, and reports into
/// `_runs/<run>/passes/<n>`.
pub fn snapshot(dependencies: &impl Dependencies) -> Result<()> {
    let deps = dependencies;
    let input = deps.read_stdin()?;
    let slot = match deps.env_var("CLAUDE_PROJECT_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),

        _ => return Err(trial_error("CLAUDE_PROJECT_DIR is not set")),
    };
    let (Some(parent), Some(name)) = (slot.parent(), slot.file_name()) else {
        return Err(trial_error(format!("{} is no slot", slot.display())));
    };
    let out = parent.join("_runs").join(name);
    let snapshot_marker = out.join("snapshot-marker");
    let call_marker = out.join("call-marker");

    let Some(snapshot_stat) = deps.stat(&snapshot_marker)? else {
        return Ok(());
    };

    let call_time = deps.stat(&call_marker)?.map(|stat| stat.modified);
    let voxj = slot_entries(deps, &slot, &|name| name.contains(".voxj"), call_time)?;

    if !voxj.is_empty() {
        let id = match serde_json::from_slice::<Value>(&input)
            .ok()
            .and_then(|input| input.get("tool_use_id").cloned())
        {
            Some(Value::String(id)) => id,

            _ => "null".into(),
        };
        deps.append_file(&out.join("voxelizes"), format!("{id}\n").as_bytes())?;
        deps.touch(&out.join("voxelized"))?;
    }

    deps.touch(&call_marker)?;

    let pngs = slot_entries(
        deps,
        &slot,
        &|name| name.ends_with(".png"),
        Some(snapshot_stat.modified),
    )?;

    if pngs.is_empty() {
        return Ok(());
    }

    let mut n = count_passes(deps, &out.join("passes"))?;

    if deps.stat(&out.join("voxelized"))?.is_some() || n == 0 {
        n += 1;
    }

    let pass = out.join("passes").join(format!("{n:02}"));
    deps.create_dir_all(&pass)?;

    let kept = slot_entries(
        deps,
        &slot,
        &|name| name.ends_with(".ts") || name.ends_with("-report.txt"),
        None,
    )?;

    for file in pngs.iter().chain(&kept) {
        let from = slot.join(file);
        let name = from.file_name().expect("a slot entry names a file");
        deps.copy_file(&from, &pass.join(name))?;
    }

    deps.remove_all(&out.join("voxelized"))?;
    deps.touch(&snapshot_marker)?;

    Ok(())
}
