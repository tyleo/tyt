use crate::{Dependencies, Result};
use std::path::PathBuf;

/// The root of the git repository holding the current directory.
pub fn repository_root(dependencies: &impl Dependencies) -> Result<PathBuf> {
    let dir = dependencies.current_dir()?;
    let root = dependencies.output(&dir, "git", &["rev-parse", "--show-toplevel"])?;

    Ok(PathBuf::from(String::from_utf8_lossy(&root).trim()))
}
