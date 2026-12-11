use tyt_meshy::{DependenciesImpl, TytMeshy};

fn main() {
    ty_clap::run_bin(
        "meshy",
        "Works with the Meshy API",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |meshy: TytMeshy| meshy.execute(DependenciesImpl),
    );
}
