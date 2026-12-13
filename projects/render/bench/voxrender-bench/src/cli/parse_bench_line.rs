use crate::cli::{BenchApp, PROFILE, profile_defaults};
use clap::{ArgMatches, Command, Error as ClapError, error::ErrorKind, parser::ValueSource};
use std::{ffi::OsString, iter};
use voxrender_bench_config::BenchConfig;

/// Parses `words`, the line after the program's name, as `app`'s `command`
/// under the line's profiles. Errors as clap does, and as a profile fails
/// to fit the subcommand.
pub fn parse_bench_line(
    config: &BenchConfig,
    app: BenchApp,
    command: Command,
    words: &[OsString],
) -> Result<ArgMatches, ClapError> {
    let line: Vec<_> = iter::once(OsString::from(command.get_name()))
        .chain(words.iter().cloned())
        .collect();

    // The first parse finds the line's profiles. Its defaults show in the
    // help.
    let mut first = command.clone();

    for &(subcommand, profile) in app.defaults() {
        first = with_profiles(config, first, subcommand, &[profile.to_owned()], &[])?;
    }

    let matches = first.try_get_matches_from(&line)?;

    let Some((subcommand, profile)) = (matches.subcommand())
        .and_then(|(name, _)| app.default_profile(name).map(|profile| (name, profile)))
    else {
        return Ok(matches);
    };

    let first_matches = matches
        .subcommand_matches(subcommand)
        .expect("the line parsed to the subcommand");

    let mut names = vec![profile.to_owned()];

    let profiles = first_matches
        .try_get_many::<String>(PROFILE)
        .expect("a subcommand that takes profiles takes the profile option");

    names.extend(profiles.into_iter().flatten().cloned());

    let explicit: Vec<_> = (first_matches.ids())
        .filter(|id| first_matches.value_source(id.as_str()) == Some(ValueSource::CommandLine))
        .map(|id| id.to_string())
        .collect();

    with_profiles(config, command, subcommand, &names, &explicit)?.try_get_matches_from(&line)
}

/// `command` with the values the profiles `names` give the options of its
/// subcommand `subcommand` as the options' defaults. The line sets the
/// options whose ids `explicit` holds, and the values of the options those
/// exclude drop out. Errors as a profile fails to fit the subcommand.
fn with_profiles(
    config: &BenchConfig,
    mut command: Command,
    subcommand: &str,
    names: &[String],
    explicit: &[String],
) -> Result<Command, ClapError> {
    let found = command
        .find_subcommand(subcommand)
        .expect("the app's defaults name its subcommands");

    let defaults = match profile_defaults(config, found, names, explicit) {
        Ok(defaults) => defaults,
        Err(reason) => return Err(command.error(ErrorKind::InvalidValue, reason)),
    };

    Ok(command.mut_subcommand(subcommand, |mut found| {
        for default in defaults {
            found = found.mut_arg(default.id, |arg| arg.default_values(default.values));
        }

        found
    }))
}
