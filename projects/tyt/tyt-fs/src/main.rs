use tyt_fs::{DependenciesImpl, TytFS};

fn main() {
    ty_clap::run_bin(
        "fs",
        "Works with the filesystem",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |fs: TytFS| fs.execute(DependenciesImpl),
    );
}
