use crate::ProfileList;
use clap::Subcommand;
use voxrender_bench_config::BenchConfig;

/// The commands on one subcommand's profiles.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileVerb {
    #[command(name = "list")]
    ProfileList(ProfileList),
}

impl ProfileVerb {
    /// The command's report on `config`'s profiles.
    pub fn execute(self, config: &BenchConfig) -> String {
        match self {
            ProfileVerb::ProfileList(list) => list.execute(config),
        }
    }
}
