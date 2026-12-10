use crate::{Dependencies, Package, Result};
use serde::Deserialize;
use std::path::Path;

/// The output of `cargo metadata`.
#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

/// The packages `cargo metadata` lists for the workspace at `root`: only the
/// workspace's own with `no_deps`, or every resolved package otherwise.
pub fn cargo_metadata(
    dependencies: &impl Dependencies,
    root: &Path,
    no_deps: bool,
) -> Result<Vec<Package>> {
    let mut args = vec!["metadata", "--format-version", "1"];

    if no_deps {
        args.push("--no-deps");
    }

    let json = dependencies.output(root, "cargo", &args)?;
    let metadata: Metadata = serde_json::from_slice(&json)?;

    Ok(metadata.packages)
}
