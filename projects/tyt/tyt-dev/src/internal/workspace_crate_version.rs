use crate::{Dependencies, Error, Result};
use std::path::Path;
use toml_edit::DocumentMut;

/// The `[package]` version of the workspace crate in `dir`, relative to the
/// workspace `root`.
pub fn workspace_crate_version(
    dependencies: &impl Dependencies,
    root: &Path,
    dir: &str,
) -> Result<String> {
    let path = root.join(dir).join("Cargo.toml");
    let text = dependencies.read_to_string(&path)?;
    let manifest: DocumentMut = text
        .parse()
        .map_err(|e| Error::Dev(format!("{}: {e}", path.display())))?;

    manifest
        .get("package")
        .and_then(|package| package.get("version"))
        .and_then(|version| version.as_str())
        .map(str::to_string)
        .ok_or_else(|| Error::Dev(format!("{} has no [package] version", path.display())))
}
