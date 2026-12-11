use tyt_claude::{DependenciesImpl, TytClaude};

fn main() {
    ty_clap::run_bin(
        "claude",
        "Works with Claude Code profiles",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |claude: TytClaude| claude.execute(DependenciesImpl),
    );
}
