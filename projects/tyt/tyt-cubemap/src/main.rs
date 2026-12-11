use tyt_cubemap::{DependenciesImpl, TytCubemap};

fn main() {
    ty_clap::run_bin(
        "cubemap",
        "Works with cubemap images",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |cubemap: TytCubemap| cubemap.execute(DependenciesImpl),
    );
}
