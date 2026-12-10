use crate::{Result, dependencies::Dependencies, report_models};
use std::{collections::HashSet, path::Path};

/// The first review sheet in `folder` by name: a PNG named for a report's
/// model, with or without `-review`.
pub fn find_sheet(dependencies: &impl Dependencies, folder: &Path) -> Result<Option<String>> {
    let stems: HashSet<String> = report_models(dependencies, folder)?.into_iter().collect();
    let mut names = dependencies.list_dir(folder)?;
    names.sort();

    Ok(names.into_iter().find(|name| is_sheet(name, &stems)))
}

/// Whether `name` is a PNG named for one of `stems`.
fn is_sheet(name: &str, stems: &HashSet<String>) -> bool {
    name.strip_suffix(".png")
        .is_some_and(|stem| stems.contains(stem.strip_suffix("-review").unwrap_or(stem)))
}
