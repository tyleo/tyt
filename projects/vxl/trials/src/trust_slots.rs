use crate::{
    Result, dependencies::Dependencies, harness_dir, home_dir, load_prompts, read_json,
    trial_error, trials_root,
};
use serde_json::{Map, Value};

/// Marks every run's slot trusted in `~/.claude.json`. A headless session
/// ignores the settings of an untrusted directory. A person runs this, never an
/// agent.
pub fn trust_slots(dependencies: &impl Dependencies) -> Result<()> {
    let deps = dependencies;
    let root = trials_root(deps)?;
    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let path = home_dir(deps)?.join(".claude.json");
    let mut config: Value = read_json(deps, &path)?;
    let config_fields = config
        .as_object_mut()
        .ok_or_else(|| trial_error(format!("{} holds no object", path.display())))?;
    let projects = config_fields
        .entry("projects")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| trial_error(format!("{} lists no projects", path.display())))?;

    for prompt in &prompts {
        for n in 1..=2 {
            let slot = root.join(prompt.run(n)).to_string_lossy().into_owned();
            let project = projects
                .entry(slot.clone())
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .ok_or_else(|| trial_error(format!("the project {slot} is no object")))?;
            project.insert("hasTrustDialogAccepted".into(), Value::Bool(true));
        }
    }

    let staged = path.with_file_name(".claude.json.trials");
    let text = serde_json::to_string_pretty(&config).expect("a JSON value serializes");
    deps.write_file(&staged, format!("{text}\n").as_bytes())?;

    Ok(deps.rename(&staged, &path)?)
}
