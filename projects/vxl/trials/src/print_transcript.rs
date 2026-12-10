use crate::{Result, RoundDirs, dependencies::Dependencies, transcript_summary, trials_root};

/// Prints a run's transcript as plain text, with images left out and long
/// text cut to `limit` characters.
pub fn print_transcript(
    dependencies: &impl Dependencies,
    round: Option<&str>,
    run: &str,
    limit: usize,
) -> Result<()> {
    let dirs = RoundDirs {
        root: trials_root(dependencies)?,
        round: round.map(String::from),
    };
    let summary = transcript_summary(dependencies, &dirs, run, limit)?;

    Ok(dependencies.write_stdout(summary.as_bytes())?)
}
