use crate::temp_counter_next;
use std::{
    env, fs,
    io::{Error as IOError, Result},
    path::PathBuf,
    process,
    time::{SystemTime, UNIX_EPOCH},
};

/// Creates a uniquely named directory under the system temp directory. The
/// name joins the process id, the time, and a process-wide counter, so no two
/// calls can pick the same one.
pub fn create_temp_dir() -> Result<PathBuf> {
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(IOError::other)?
        .as_nanos();

    let pid = process::id();
    let n = temp_counter_next();

    let path = env::temp_dir().join(format!("tyt-{pid}-{now_ns}-{n}"));
    fs::create_dir(&path)?;
    Ok(path)
}
