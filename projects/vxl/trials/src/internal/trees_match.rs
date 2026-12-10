use crate::{Result, dependencies::Dependencies, tree_files};
use std::path::Path;

/// Whether the folders `a` and `b` hold the same files with the same bytes.
pub fn trees_match(dependencies: &impl Dependencies, a: &Path, b: &Path) -> Result<bool> {
    let files = tree_files(dependencies, a)?;

    if files != tree_files(dependencies, b)? {
        return Ok(false);
    }

    for file in files {
        if dependencies.read_file(&a.join(&file))? != dependencies.read_file(&b.join(&file))? {
            return Ok(false);
        }
    }

    Ok(true)
}
