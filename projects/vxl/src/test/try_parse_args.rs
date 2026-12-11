use clap::{Args, Error as ClapError, Parser};

/// A command carrying only `A`'s flags.
#[derive(Parser)]
struct Cli<A: Args> {
    #[command(flatten)]
    args: A,
}

/// `A` parsed from `args`.
pub fn try_parse_args<A: Args>(args: &[&str]) -> Result<A, ClapError> {
    let mut argv = vec!["cli"];
    argv.extend_from_slice(args);
    Cli::<A>::try_parse_from(argv).map(|cli| cli.args)
}
