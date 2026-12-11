use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    process::Output,
};

/// Fields from a failed external command execution.
#[derive(Debug)]
pub struct ExecFailed {
    /// The process exit code, or `None` when a signal ended the process.
    pub exit_code: Option<i32>,

    /// The captured standard output.
    pub stdout: String,

    /// The captured standard error.
    pub stderr: String,
}

impl Display for ExecFailed {
    /// Writes how the process ended, then any captured stdout and stderr. A
    /// caller prefixes the program's name.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.exit_code {
            Some(code) => write!(f, "exited with code {code}")?,
            None => write!(f, "killed by signal")?,
        }
        if !self.stdout.is_empty() {
            write!(f, "\nstdout:\n{}", self.stdout)?;
        }
        if !self.stderr.is_empty() {
            write!(f, "\nstderr:\n{}", self.stderr)?;
        }
        Ok(())
    }
}

impl From<Output> for ExecFailed {
    fn from(output: Output) -> Self {
        ExecFailed {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }
}
