use crate::cli::PROFILE;
use clap::{Arg, ArgAction, Command};

/// The option of `command` whose long name is `long`, where a profile can
/// set it.
pub fn profile_option<'c>(command: &'c Command, long: &str) -> Option<&'c Arg> {
    (command.get_arguments()).find(|arg| takes_profile(arg) && arg.get_long() == Some(long))
}

/// Whether a profile can set `arg`: an option besides help, the version,
/// and the profiles themselves.
fn takes_profile(arg: &Arg) -> bool {
    let shows = matches!(
        arg.get_action(),
        ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version
    );

    !shows && arg.get_id() != PROFILE
}
