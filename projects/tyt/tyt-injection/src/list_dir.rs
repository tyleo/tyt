use std::{
    fs,
    io::Result,
    path::{Path, PathBuf},
};

/// Returns sorted file paths from a directory listing. An entry that cannot be
/// read is an error.
pub fn list_dir(path: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(path)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<Vec<PathBuf>>>()?;
    paths.sort();
    Ok(paths)
}
