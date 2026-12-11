use tyt_oai::{DependenciesImpl, TytOAI};

fn main() {
    ty_clap::run_bin(
        "oai",
        "Works with the OpenAI API",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |oai: TytOAI| oai.execute(DependenciesImpl),
    );
}
