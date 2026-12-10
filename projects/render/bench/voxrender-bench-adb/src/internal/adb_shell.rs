use crate::{Dependencies, Result};

/// Runs `args` in the headset's shell and returns what it printed, with
/// its carriage returns dropped.
pub fn adb_shell(dependencies: &impl Dependencies, args: &[&str]) -> Result<String> {
    let mut all = vec!["shell"];

    all.extend_from_slice(args);

    let text = String::from_utf8(dependencies.output("adb", &all)?)?;

    Ok(text.replace('\r', ""))
}
