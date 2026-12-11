use tyt_material::{DependenciesImpl, TytMaterial};

fn main() {
    ty_clap::run_bin(
        "material",
        "Works with material textures",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |material: TytMaterial| material.execute(DependenciesImpl),
    );
}
