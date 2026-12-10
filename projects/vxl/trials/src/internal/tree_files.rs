use crate::{Result, dependencies::Dependencies};
use std::path::Path;

/// The paths of the files under `dir`, relative to it and sorted.
pub fn tree_files(dependencies: &impl Dependencies, dir: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    collect(dependencies, dir, "", &mut files)?;
    files.sort();

    Ok(files)
}

fn collect(
    dependencies: &impl Dependencies,
    dir: &Path,
    prefix: &str,
    files: &mut Vec<String>,
) -> Result<()> {
    for name in dependencies.list_dir(dir)? {
        let path = dir.join(&name);
        let relative = format!("{prefix}{name}");

        match dependencies.stat(&path)? {
            Some(stat) if stat.is_dir => {
                collect(dependencies, &path, &format!("{relative}/"), files)?
            }

            Some(stat) if stat.is_file => files.push(relative),

            _ => {}
        }
    }

    Ok(())
}
