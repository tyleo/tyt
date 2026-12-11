use std::{ffi::OsStr, io::Error as IOError, process::Command, result::Result as StdResult};
use tyt_common::ExecFailed;

/// Executes an external command and returns its stdout, mapping errors through
/// the provided constructors. A non-zero exit code or any stderr output is a
/// failure.
pub fn exec_map<I, S, E>(
    program: &str,
    args: I,
    map_io: impl FnOnce(IOError) -> E,
    map_failed: impl FnOnce(ExecFailed) -> E,
) -> StdResult<Vec<u8>, E>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = Command::new(program).args(args).output().map_err(map_io)?;

    if !output.status.success() || !output.stderr.is_empty() {
        return Err(map_failed(output.into()));
    }

    Ok(output.stdout)
}
