use crate::{Result, RoundDirs, dependencies::Dependencies, summarize_transcript, transcript_path};
use std::collections::HashSet;

/// The summary of `run`'s transcript with long text cut to `limit`
/// characters. The run's `voxelizes` log picks its passes.
pub fn transcript_summary(
    dependencies: &impl Dependencies,
    dirs: &RoundDirs,
    run: &str,
    limit: usize,
) -> Result<String> {
    let path = transcript_path(dependencies, dirs, run)?;
    let lines = String::from_utf8_lossy(&dependencies.read_file(&path)?).into_owned();
    let log = dirs.runs_dir().join(run).join("voxelizes");
    let voxelizes: Option<HashSet<String>> = match dependencies.stat(&log)? {
        Some(_) => Some(
            String::from_utf8_lossy(&dependencies.read_file(&log)?)
                .split_whitespace()
                .map(String::from)
                .collect(),
        ),

        None => None,
    };

    Ok(summarize_transcript(
        &path.to_string_lossy(),
        &lines,
        voxelizes.as_ref(),
        limit,
    ))
}
