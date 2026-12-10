use crate::{
    Result, RoundDirs, dependencies::Dependencies, transcript_errors, transcript_summary,
    trials_root,
};

/// Prints each failed tool call in a run's transcript with the command before
/// it.
pub fn print_errors(
    dependencies: &impl Dependencies,
    round: Option<&str>,
    run: &str,
) -> Result<()> {
    let dirs = RoundDirs {
        root: trials_root(dependencies)?,
        round: round.map(String::from),
    };
    let summary = transcript_summary(dependencies, &dirs, run, 600)?;

    Ok(dependencies.write_stdout(transcript_errors(&summary).as_bytes())?)
}
