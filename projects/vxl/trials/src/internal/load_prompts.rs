use crate::{Result, TrialPrompt, dependencies::Dependencies, trial_error};
use std::path::Path;

/// The prompts in `prompts.json` under `harness`.
pub fn load_prompts(dependencies: &impl Dependencies, harness: &Path) -> Result<Vec<TrialPrompt>> {
    let path = harness.join("prompts.json");
    let bytes = dependencies.read_file(&path)?;

    serde_json::from_slice(&bytes).map_err(|e| trial_error(format!("{}: {e}", path.display())))
}
