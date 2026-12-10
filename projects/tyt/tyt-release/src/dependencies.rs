use crate::Result;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

/// Dependencies for release steps.
pub trait Dependencies {
    /// The current directory.
    fn current_dir(&self) -> Result<PathBuf>;

    /// Runs `program` with `args` in `dir` and returns its stdout. Errors when
    /// it fails, with its stderr.
    fn output(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Vec<u8>>;

    /// Runs `program` with `args` in `dir` without showing its output, and
    /// returns whether it succeeded.
    fn succeeds(&self, dir: &Path, program: &str, args: &[&str]) -> Result<bool>;

    /// Runs `program` with `args` in `dir` on the terminal. Errors when it
    /// fails.
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<()>;

    /// Runs `program` with `args` in `dir` on the terminal, and returns whether
    /// it succeeded beside a copy of its stderr.
    fn run_keeping_stderr(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
    ) -> Result<(bool, String)>;

    /// Sends a GET request to `url` and returns the status and body.
    fn http_get(&self, url: &str) -> Result<(u16, Vec<u8>)>;

    /// Reads the file at `path` as UTF-8 text.
    fn read_to_string(&self, path: &Path) -> Result<String>;

    /// Writes `contents` to `path`, replacing any existing file.
    fn write(&self, path: &Path, contents: &str) -> Result<()>;

    /// Waits for `duration`.
    fn sleep(&self, duration: Duration);

    /// Writes `contents` to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;
}
