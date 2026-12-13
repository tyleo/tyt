use crate::{LineStream, Repeating, Result};
use std::{path::Path, time::Duration};
use voxrender_bench_config::BenchConfig;

/// Dependencies for runs of the Quest app.
pub trait Dependencies {
    /// Runs `program` with `args` and returns its stdout. Errors when it
    /// fails, with its stderr.
    fn output(&self, program: &str, args: &[&str]) -> Result<Vec<u8>>;

    /// Starts `program` with `args` and streams its stdout's lines. Its
    /// stdin stays open until the stream drops or this process ends, and
    /// dropping the stream ends the program.
    fn stream(&self, program: &str, args: &[&str]) -> Result<LineStream>;

    /// Runs `program` with `args` every `period` until the repetition
    /// drops. A run that fails goes unreported.
    fn repeat(&self, program: &str, args: &[&str], period: Duration) -> Result<Repeating>;

    /// Whether Ctrl-C has asked the run to stop. The first call takes
    /// Ctrl-C over. A second Ctrl-C then ends the process.
    fn interrupted(&self) -> Result<bool>;

    /// Waits for `duration`.
    fn sleep(&self, duration: Duration);

    /// Creates `path` and any missing parent directories.
    fn create_dir_all(&self, path: &Path) -> Result<()>;

    /// Writes `contents` to `path`, replacing any existing file.
    fn write(&self, path: &Path, contents: &[u8]) -> Result<()>;

    /// Removes the file at `path`.
    fn remove_file(&self, path: &Path) -> Result<()>;

    /// The bench config the working directory sees, as
    /// [`BenchConfig::load`] reads it.
    fn bench_config(&self) -> Result<BenchConfig>;

    /// Writes `contents` to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;
}
