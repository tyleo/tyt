use tyt_vmax::{DependenciesImpl, TytVMax};

fn main() {
    ty_clap::run_bin(
        "vmax",
        "Works with Voxel Max packages",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |vmax: TytVMax| vmax.execute(DependenciesImpl),
    );
}
