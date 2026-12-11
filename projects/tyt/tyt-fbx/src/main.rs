use tyt_fbx::{DependenciesImpl, TytFbx};

fn main() {
    ty_clap::run_bin(
        "fbx",
        "Works with FBX files",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |fbx: TytFbx| fbx.execute(DependenciesImpl),
    );
}
