use crate::PackageDependency;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// A crate as `cargo metadata` lists it.
#[derive(Clone, Debug, Deserialize)]
pub struct Package {
    /// The crate's name.
    pub name: String,

    /// The crate's version.
    pub version: String,

    /// The path of the crate's `Cargo.toml`.
    pub manifest_path: PathBuf,

    /// Where the crate comes from, or `None` for a workspace crate.
    pub source: Option<String>,

    /// The crate's dependencies of every kind.
    pub dependencies: Vec<PackageDependency>,
}

impl Package {
    /// The folder holding the crate's `Cargo.toml`.
    pub fn dir(&self) -> &Path {
        self.manifest_path
            .parent()
            .expect("a manifest sits in a folder")
    }
}
