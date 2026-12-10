use std::{ffi::OsString, path::PathBuf, time::Duration};

/// A headless session that reads standard input from a file and writes its
/// output streams to files.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionCommand {
    /// The program to run.
    pub program: String,

    /// The program's arguments.
    pub args: Vec<OsString>,

    /// The directory the program runs in.
    pub dir: PathBuf,

    /// Environment variables removed from the program's environment.
    pub env_remove: Vec<String>,

    /// A directory put first on the program's `PATH`.
    pub path_prefix: PathBuf,

    /// The file standard input reads.
    pub stdin: PathBuf,

    /// The file standard output writes.
    pub stdout: PathBuf,

    /// The file standard error writes.
    pub stderr: PathBuf,

    /// How long the program may run before it is killed.
    pub timeout: Duration,
}
