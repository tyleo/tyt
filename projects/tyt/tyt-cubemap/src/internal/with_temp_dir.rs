use crate::{Dependencies, Result};
use std::path::Path;

/// Runs `body` in a fresh temp directory and removes the directory afterwards,
/// whether or not `body` succeeded.
pub fn with_temp_dir(
    deps: &impl Dependencies,
    body: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let tmp_dir = deps.create_temp_dir()?;
    let result = body(&tmp_dir);
    deps.remove_dir_all(&tmp_dir)?;
    result
}
