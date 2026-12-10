use crate::{LineStream, Result};
use std::{path::Path, time::Duration};

/// Dependencies for runs of the Quest app.
pub trait Dependencies {
    /// Runs `program` with `args` and returns its stdout. Errors when it
    /// fails, with its stderr.
    fn output(&self, program: &str, args: &[&str]) -> Result<Vec<u8>>;

    /// Starts `program` with `args` and streams its stdout's lines.
    /// Dropping the stream ends the program.
    fn stream(&self, program: &str, args: &[&str]) -> Result<LineStream>;

    /// Whether Ctrl-C has asked the run to stop. The first call takes
    /// Ctrl-C over. A second Ctrl-C then ends the process.
    fn interrupted(&self) -> Result<bool>;

    /// Waits for `duration`.
    fn sleep(&self, duration: Duration);

    /// Creates `path` and any missing parent directories.
    fn create_dir_all(&self, path: &Path) -> Result<()>;

    /// Writes `contents` to `path`, replacing any existing file.
    fn write(&self, path: &Path, contents: &[u8]) -> Result<()>;

    /// Writes `contents` to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;
}
