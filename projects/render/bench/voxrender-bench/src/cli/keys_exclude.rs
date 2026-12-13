use crate::cli::{args_exclude, profile_option};
use clap::Command;
use std::iter;
use voxrender_bench_config::long_name;

/// Whether the profile keys `a` and `b` set options that exclude each other
/// in one of `commands` or their subcommands.
pub fn keys_exclude(commands: &[&Command], a: &str, b: &str) -> bool {
    let [a, b] = [a, b].map(long_name);

    (commands.iter())
        .flat_map(|&command| iter::once(command).chain(command.get_subcommands()))
        .any(
            |command| match (profile_option(command, &a), profile_option(command, &b)) {
                (Some(a), Some(b)) => args_exclude(command, a, b),
                _ => false,
            },
        )
}
