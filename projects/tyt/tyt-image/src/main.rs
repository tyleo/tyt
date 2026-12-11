use tyt_image::{DependenciesImpl, TytImage};

fn main() {
    ty_clap::run_bin(
        "image",
        "Works with images",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |image: TytImage| image.execute(DependenciesImpl),
    );
}
