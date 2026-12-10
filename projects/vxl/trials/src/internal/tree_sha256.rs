use crate::{Result, dependencies::Dependencies, sha256, tree_files};
use std::path::Path;

/// One digest of every file under `dir`: the SHA-256 of the `shasum -a 256`
/// listing of its files by relative path, as the shell harness took it.
pub fn tree_sha256(dependencies: &impl Dependencies, dir: &Path) -> Result<String> {
    let mut listing = String::new();

    for file in tree_files(dependencies, dir)? {
        let digest = sha256(&dependencies.read_file(&dir.join(&file))?);
        listing.push_str(&format!("{digest}  {file}\n"));
    }

    Ok(sha256(listing.as_bytes()))
}
