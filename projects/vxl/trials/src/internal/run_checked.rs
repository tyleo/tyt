use crate::{Result, dependencies::Dependencies, trial_error};
use std::{ffi::OsString, path::Path};

/// Runs `program` with `args` and returns its standard output, erroring when
/// it fails.
pub fn run_checked(
    dependencies: &impl Dependencies,
    program: &Path,
    args: &[OsString],
) -> Result<Vec<u8>> {
    let output = dependencies.run_capture(program, args, None)?;

    if !output.success() {
        return Err(trial_error(format!(
            "{} failed: {}",
            program.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }

    Ok(output.stdout)
}
