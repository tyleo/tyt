use crate::{Result, dependencies::Dependencies};
use std::path::Path;

/// The pass folders in `passes`, those whose names start with a digit. A
/// missing folder holds none.
pub fn count_passes(dependencies: &impl Dependencies, passes: &Path) -> Result<usize> {
    if dependencies.stat(passes)?.is_none_or(|stat| !stat.is_dir) {
        return Ok(0);
    }

    Ok(dependencies
        .list_dir(passes)?
        .iter()
        .filter(|name| name.starts_with(|c: char| c.is_ascii_digit()))
        .count())
}
