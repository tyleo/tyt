use crate::{
    Result, dependencies::Dependencies, harness_dir, home_dir, load_prompts, read_json,
    slot_project_dir, trial_error, trials_root,
};
use serde_json::Value;

/// Moves the live round aside to `rounds/<round>`, with each session's full
/// transcript, any memory it wrote, and each arm's vxl binary and skill. Each
/// slot keeps its `.claude` folder for the next round. Prints the round's new
/// folder.
pub fn archive_round(dependencies: &impl Dependencies, round: &str) -> Result<()> {
    let deps = dependencies;
    let root = trials_root(deps)?;
    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let home = home_dir(deps)?;
    let runs = root.join("_runs");
    let dest = root.join("rounds").join(round);

    if deps.stat(&runs)?.is_none_or(|stat| !stat.is_dir) {
        return Err(trial_error(format!("no round in {}", root.display())));
    }

    if deps.stat(&dest)?.is_some() {
        return Err(trial_error(format!("{} exists", dest.display())));
    }

    for n in 1..=2 {
        if deps
            .stat(&root.join(format!("_harness/arm-{n}")))?
            .is_none_or(|stat| !stat.is_dir)
        {
            return Err(trial_error(format!(
                "no arm {n} in {}; set the round up with `tyt vxl dev trials setup`",
                root.join("_harness").display()
            )));
        }
    }

    deps.create_dir_all(&dest.join("slots"))?;

    for n in 1..=2 {
        deps.copy_tree(
            &root.join(format!("_harness/arm-{n}")),
            &dest.join(format!("arm-{n}")),
        )?;
    }

    for prompt in &prompts {
        for n in 1..=2 {
            let run = prompt.run(n);
            let slot = root.join(&run);
            let kept = dest.join("slots").join(&run);
            deps.create_dir_all(&kept)?;

            for name in deps.list_dir(&slot)? {
                if name != ".claude" {
                    deps.rename(&slot.join(&name), &kept.join(&name))?;
                }
            }

            let record = runs.join(&run);
            let result = record.join("result.json");

            if deps.stat(&result)?.is_none_or(|stat| stat.len == 0) {
                continue;
            }

            let id = match read_json::<Value>(deps, &result)?.get("session_id") {
                Some(Value::String(id)) => id.clone(),

                _ => {
                    return Err(trial_error(format!(
                        "{} holds no session_id",
                        result.display()
                    )));
                }
            };
            let project = slot_project_dir(&home, &slot);
            let transcript = project.join(format!("{id}.jsonl"));

            if deps.stat(&transcript)?.is_some_and(|stat| stat.is_file) {
                deps.copy_file(&transcript, &record.join("session.jsonl"))?;
            }

            if deps
                .stat(&project.join(&id))?
                .is_some_and(|stat| stat.is_dir)
            {
                deps.copy_tree(&project.join(&id), &record.join("session"))?;
            }

            let memory = project.join("memory");

            if deps.stat(&memory)?.is_some_and(|stat| stat.is_dir)
                && !deps.list_dir(&memory)?.is_empty()
            {
                deps.rename(&memory, &record.join("memory"))?;
            }
        }
    }

    deps.rename(&runs, &dest.join("runs"))?;

    for folder in ["findings", "gallery"] {
        if deps
            .stat(&root.join(folder))?
            .is_some_and(|stat| stat.is_dir)
        {
            deps.rename(&root.join(folder), &dest.join(folder))?;
        }
    }

    Ok(deps.write_stdout(format!("{}\n", dest.display()).as_bytes())?)
}
