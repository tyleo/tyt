use crate::{Result, dependencies::Dependencies, trial_error};
use serde::de::DeserializeOwned;
use std::path::Path;

/// The JSON document at `path` as a `T`.
pub fn read_json<T: DeserializeOwned>(dependencies: &impl Dependencies, path: &Path) -> Result<T> {
    let bytes = dependencies.read_file(path)?;

    serde_json::from_slice(&bytes).map_err(|e| trial_error(format!("{}: {e}", path.display())))
}
