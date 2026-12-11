use crate::{RelConfig, Result};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// Dependencies for this crate's operations.
pub trait Dependencies {
    /// Creates all missing parent directories for the given path.
    fn create_dir_all(&self, path: &Path) -> Result<()>;

    /// Returns the current working directory.
    fn current_dir(&self) -> Result<PathBuf>;

    /// Executes `rg` with the given arguments and returns stdout.
    fn exec_rg<I, S>(&self, args: I) -> Result<Vec<u8>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>;

    /// Returns the merged `fs.rel` configuration from `.tytconfig` and
    /// `.tytusrconfig`, or errors with `ConfigNotFound` if neither file is
    /// found.
    fn rel_config(&self) -> Result<RelConfig>;

    /// Moves a file from one path to another.
    fn rename(&self, from: &Path, to: &Path) -> Result<()>;

    /// Returns the `fs.move-to-scratch.scratchDir` from `.tytconfig`,
    /// resolved against the git root, or errors with
    /// `ScratchDirNotConfigured` if it is not set.
    fn scratch_dir(&self) -> Result<PathBuf>;

    /// Writes bytes to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;
}
