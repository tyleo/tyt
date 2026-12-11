use crate::{Error, Result};
use std::process::Command;

/// The value of the system property `name`, or an empty string when the
/// property is unset.
pub fn getprop(name: &str) -> Result<String> {
    let output = Command::new("getprop")
        .arg(name)
        .output()
        .map_err(Error::Getprop)?;

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
