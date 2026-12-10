use clap::{CommandFactory, Parser, Subcommand};
use std::process;
use ty_clap::{Completion, DependenciesImpl as ClapDependenciesImpl};
use tyt_release::{DependenciesImpl, TytRelease};

/// Releases the named workspace crates and only the workspace crates they
/// need.
#[derive(Clone, Debug, Parser)]
#[command(version)]
struct Cli {
    #[clap(subcommand)]
    command: Command,
}

#[derive(Clone, Debug, Subcommand)]
enum Command {
    /// Sets up other tools to work with tyt-release.
    #[command(name = "integration", subcommand)]
    Integration(Integration),

    #[command(flatten)]
    TytRelease(TytRelease),
}

/// The commands that set up other tools to work with tyt-release.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
enum Integration {
    /// Prints and installs shell completions.
    #[command(name = "completion", subcommand)]
    Completion(Completion),
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Integration(Integration::Completion(completion)) => {
            if let Err(e) = completion.execute(&ClapDependenciesImpl, Cli::command(), "tyt-release")
            {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }

        Command::TytRelease(release) => {
            if let Err(e) = release.execute(DependenciesImpl) {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
    }
}
