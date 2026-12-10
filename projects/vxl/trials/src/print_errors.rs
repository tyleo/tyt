use crate::{Result, RoundDirs, dependencies::Dependencies, transcript_errors, transcript_summary};

/// Prints each failed tool call in a run's transcript with the command before
/// it.
pub fn print_errors(
    dependencies: &impl Dependencies,
    round: Option<&str>,
    run: &str,
) -> Result<()> {
    let dirs = RoundDirs::open(dependencies, round)?;
    let summary = transcript_summary(dependencies, &dirs, run, 600)?;

    Ok(dependencies.write_stdout(transcript_errors(&summary).as_bytes())?)
}
