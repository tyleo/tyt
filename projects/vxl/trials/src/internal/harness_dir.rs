use crate::{Result, dependencies::Dependencies, trial_error};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// The repository folder that holds the trials' prompts, slot settings, and
/// page templates. The current directory has to sit inside the repository.
pub fn harness_dir(dependencies: &impl Dependencies) -> Result<PathBuf> {
    Ok(repository_root(dependencies)?.join("projects/vxl/trials"))
}

/// The top of the git repository holding the current directory.
fn repository_root(dependencies: &impl Dependencies) -> Result<PathBuf> {
    let args = [
        OsString::from("rev-parse"),
        OsString::from("--show-toplevel"),
    ];
    let output = dependencies.run_capture(Path::new("git"), &args, None)?;

    if !output.success() {
        return Err(trial_error(format!(
            "the trial commands run inside the tyt repository: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }

    Ok(PathBuf::from(
        String::from_utf8_lossy(&output.stdout).trim(),
    ))
}
