use crate::{Result, dependencies::Dependencies, trial_error};
use serde_json::Value;
use std::path::Path;

/// The JSON document at `path`.
pub fn read_json(dependencies: &impl Dependencies, path: &Path) -> Result<Value> {
    let bytes = dependencies.read_file(path)?;

    serde_json::from_slice(&bytes).map_err(|e| trial_error(format!("{}: {e}", path.display())))
}
