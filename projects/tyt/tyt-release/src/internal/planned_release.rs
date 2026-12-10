use crate::{Package, PlannedBump};
use std::path::PathBuf;

/// A release plan beside the workspace it plans for.
pub struct PlannedRelease {
    /// The repository root.
    pub root: PathBuf,

    /// The workspace's crates.
    pub packages: Vec<Package>,

    /// The plan's lines, new crates first.
    pub bumps: Vec<PlannedBump>,
}
