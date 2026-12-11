use crate::{Completion, DependenciesImpl};
use clap::{Command, FromArgMatches, Subcommand};
use std::{fmt::Display, process};

/// The commands that set up other tools to work with a binary.
#[derive(Subcommand)]
#[command(subcommand_value_name = "command")]
enum Integration {
    /// Prints and installs shell completions.
    #[command(name = "completion", subcommand)]
    Completion(Completion),
}

/// Runs the binary `bin`, whose help opens with `about` and whose `--version`
/// prints `name` and `version`. Its command line holds an `integration` group
/// beside its own commands `C`, which `execute` runs. Prints any error and
/// exits with status 1.
pub fn run_bin<C: Subcommand, E: Display>(
    bin: &str,
    about: &'static str,
    name: &'static str,
    version: &'static str,
    execute: impl FnOnce(C) -> Result<(), E>,
) {
    let integration = Integration::augment_subcommands(Command::new("integration"))
        .about(format!("Sets up other tools to work with {bin}"))
        .subcommand_required(true)
        .arg_required_else_help(true);

    // The about goes on after `C`'s commands, since a doc comment on `C` sets
    // one too.
    let command = C::augment_subcommands(Command::new(name).subcommand(integration))
        .about(about)
        .long_about(None)
        .version(version)
        .subcommand_required(true)
        .arg_required_else_help(true);

    let matches = command.clone().get_matches();

    let result = match matches.subcommand() {
        Some(("integration", integration)) => {
            let Integration::Completion(completion) =
                Integration::from_arg_matches(integration).unwrap_or_else(|e| e.exit());

            completion
                .execute(&DependenciesImpl, command, bin)
                .map_err(|e| e.to_string())
        }

        _ => {
            let own = C::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());

            execute(own).map_err(|e| e.to_string())
        }
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        process::exit(1);
    }
}
