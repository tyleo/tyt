use tyt_dev::{DependenciesImpl, TytDev};

fn main() {
    ty_clap::run_bin(
        "tyt-dev",
        "The commands for working on the tyt repository",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |dev: TytDev| dev.execute(DependenciesImpl),
    );
}
