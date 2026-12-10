use crate::{Result, dependencies::Dependencies};
use std::path::Path;

/// The PNGs in `folder` other than `sheet`, sorted.
pub fn other_renders(
    dependencies: &impl Dependencies,
    folder: &Path,
    sheet: Option<&str>,
) -> Result<Vec<String>> {
    let mut names: Vec<String> = dependencies
        .list_dir(folder)?
        .into_iter()
        .filter(|name| name.ends_with(".png") && Some(name.as_str()) != sheet)
        .collect();
    names.sort();

    Ok(names)
}
