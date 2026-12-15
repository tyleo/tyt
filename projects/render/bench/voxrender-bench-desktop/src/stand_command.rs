use clap::Subcommand;
use std::fmt::Write;
use voxrender_bench_config::BenchConfig;

/// The `stand` command group.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum StandCommand {
    /// Lists the stands `gallery --place` takes by name, each with its pin
    /// and the `.voxbenchconfig` that supplies it.
    #[command(name = "list")]
    StandList,
}

impl StandCommand {
    /// The command's report on `config`'s stands.
    pub fn execute(self, config: &BenchConfig) -> String {
        match self {
            StandCommand::StandList => {
                let mut list = String::new();

                for (name, stand, origin) in config.stands() {
                    writeln!(list, "{name}: {stand} ({origin})")
                        .expect("a string takes every write");
                }

                list
            }
        }
    }
}
