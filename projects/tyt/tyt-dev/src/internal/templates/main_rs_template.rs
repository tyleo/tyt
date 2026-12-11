/// Renders a new crate's `src/main.rs` that runs `root_enum` beside the
/// `integration completion` commands. The about drops a trailing period, as a
/// clap doc comment does.
pub fn main_rs_template(module: &str, root_enum: &str, command: &str, description: &str) -> String {
    let about = description.strip_suffix('.').unwrap_or(description);

    format!(
        r#"use {module}::{{DependenciesImpl, {root_enum}}};

fn main() {{
    ty_clap::run_bin(
        "{command}",
        {about:?},
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |cmd: {root_enum}| cmd.execute(DependenciesImpl),
    );
}}
"#
    )
}
