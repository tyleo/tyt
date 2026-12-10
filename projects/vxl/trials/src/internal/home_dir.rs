use crate::{Result, dependencies::Dependencies, trial_error};
use std::path::PathBuf;

/// The home directory from `HOME`.
pub fn home_dir(dependencies: &impl Dependencies) -> Result<PathBuf> {
    match dependencies.env_var("HOME") {
        Some(home) if !home.is_empty() => Ok(PathBuf::from(home)),

        _ => Err(trial_error("HOME is not set")),
    }
}
