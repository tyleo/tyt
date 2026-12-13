use crate::ProfileVerb;
use clap::Subcommand;
use voxrender_bench_config::BenchConfig;

/// The `profile` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileCommand {
    /// Inspects the profiles `gallery --profile` can apply.
    #[command(
        name = "gallery",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `gallery --profile` can apply, grouped by the \
             `.voxbenchconfig` that supplies each. Built-in profiles group under `built in`"
        ))
    )]
    ProfileGallery(ProfileVerb),

    /// Inspects the profiles `view --profile` can apply.
    #[command(
        name = "view",
        subcommand,
        mut_subcommand("list", |list| list.about(
            "Lists the profiles `view --profile` can apply, grouped by the \
             `.voxbenchconfig` that supplies each. Built-in profiles group under `built in`"
        ))
    )]
    ProfileView(ProfileVerb),
}

impl ProfileCommand {
    /// The command's report on `config`'s profiles.
    pub fn execute(self, config: &BenchConfig) -> String {
        match self {
            ProfileCommand::ProfileGallery(verb) | ProfileCommand::ProfileView(verb) => {
                verb.execute(config)
            }
        }
    }
}
