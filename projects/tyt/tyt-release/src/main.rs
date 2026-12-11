use tyt_release::{DependenciesImpl, TytRelease};

fn main() {
    ty_clap::run_bin(
        "tyt-release",
        "Releases the named workspace crates and only the workspace crates they need",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |release: TytRelease| release.execute(DependenciesImpl),
    );
}
