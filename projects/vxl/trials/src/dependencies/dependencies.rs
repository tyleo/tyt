use crate::dependencies::{FileStat, ProgramOutput, SessionCommand};
use std::{
    ffi::OsString,
    io::Result as IOResult,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use tempfile::TempDir;

/// The side effects the trial commands perform: files, processes, the
/// environment, and the clock.
pub trait Dependencies {
    /// The value of the environment variable `name`, when set.
    fn env_var(&self, name: &str) -> Option<OsString>;

    /// The current directory.
    fn current_dir(&self) -> IOResult<PathBuf>;

    /// The path of the running executable.
    fn current_exe(&self) -> IOResult<PathBuf>;

    /// The arguments this process was started with, the program first.
    fn args(&self) -> Vec<String>;

    /// Reads all of standard input.
    fn read_stdin(&self) -> IOResult<Vec<u8>>;

    /// The current time.
    fn now(&self) -> SystemTime;

    /// Blocks for `duration`.
    fn sleep(&self, duration: Duration);

    /// Reads the file at `path`.
    fn read_file(&self, path: &Path) -> IOResult<Vec<u8>>;

    /// Writes `bytes` to `path`, replacing any file there.
    fn write_file(&self, path: &Path, bytes: &[u8]) -> IOResult<()>;

    /// Appends `bytes` to `path`, creating the file when missing.
    fn append_file(&self, path: &Path, bytes: &[u8]) -> IOResult<()>;

    /// Creates the file at `path` when missing and sets its modified time to
    /// now.
    fn touch(&self, path: &Path) -> IOResult<()>;

    /// What sits at `path`, following symlinks, or `None` when nothing does.
    fn stat(&self, path: &Path) -> IOResult<Option<FileStat>>;

    /// The names of the entries in the directory at `path`, in no order.
    fn list_dir(&self, path: &Path) -> IOResult<Vec<String>>;

    /// Creates `path` and any missing parents.
    fn create_dir_all(&self, path: &Path) -> IOResult<()>;

    /// Removes the file or directory tree at `path`. A missing path passes.
    fn remove_all(&self, path: &Path) -> IOResult<()>;

    /// Removes the empty directory at `path`.
    fn remove_dir(&self, path: &Path) -> IOResult<()>;

    /// Moves `from` to `to`.
    fn rename(&self, from: &Path, to: &Path) -> IOResult<()>;

    /// Copies the file `from` to `to` with its permissions.
    fn copy_file(&self, from: &Path, to: &Path) -> IOResult<()>;

    /// Copies everything inside the directory `from` into the directory `to`,
    /// creating `to` when missing.
    fn copy_tree(&self, from: &Path, to: &Path) -> IOResult<()>;

    /// The first executable named `name` on `PATH`.
    fn find_program(&self, name: &str) -> Option<PathBuf>;

    /// Runs `program` with `args`, in `dir` when given, and captures its
    /// output.
    fn run_capture(
        &self,
        program: &Path,
        args: &[OsString],
        dir: Option<&Path>,
    ) -> IOResult<ProgramOutput>;

    /// Runs `command` to its end or its timeout. Returns the exit code, `128`
    /// plus the signal when a signal ended it, and `142` on the timeout.
    fn run_session(&self, command: &SessionCommand) -> IOResult<i32>;

    /// Creates a temporary directory removed on drop.
    fn create_temp_dir(&self) -> IOResult<TempDir>;

    /// Writes `bytes` to standard output.
    fn write_stdout(&self, bytes: &[u8]) -> IOResult<()>;

    /// Writes `bytes` to standard error.
    fn write_stderr(&self, bytes: &[u8]) -> IOResult<()>;
}
