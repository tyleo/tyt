use crate::{Result, dependencies::Dependencies};
use std::path::Path;

/// The stems of the models in `folder`, each named by a `<stem>-report.txt`,
/// sorted.
pub fn report_models(dependencies: &impl Dependencies, folder: &Path) -> Result<Vec<String>> {
    let mut stems: Vec<String> = dependencies
        .list_dir(folder)?
        .into_iter()
        .filter_map(|name| name.strip_suffix("-report.txt").map(String::from))
        .collect();
    stems.sort();

    Ok(stems)
}
