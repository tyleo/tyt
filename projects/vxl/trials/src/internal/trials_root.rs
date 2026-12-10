use crate::{Result, dependencies::Dependencies, home_dir};
use std::path::PathBuf;

/// The folder the trials run in: `$VOXEL_TRIALS`, or `~/voxel-trials` when
/// that is unset or empty.
pub fn trials_root(dependencies: &impl Dependencies) -> Result<PathBuf> {
    match dependencies.env_var("VOXEL_TRIALS") {
        Some(root) if !root.is_empty() => Ok(PathBuf::from(root)),

        _ => Ok(home_dir(dependencies)?.join("voxel-trials")),
    }
}
