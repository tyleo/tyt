/// Renders a new crate's `Cargo.toml` with its binary named `command`. It
/// requires `ty_clap`, `tyt_common`, and `tyt_injection` at the versions given,
/// which the workspace's crates hold.
pub fn cargo_toml_template(
    package: &str,
    command: &str,
    description: &str,
    ty_clap: &str,
    tyt_common: &str,
    tyt_injection: &str,
) -> String {
    format!(
        r#"[package]
name = "{package}"
version = "0.1.0"
edition = "2024"
license-file = "LICENSE"
repository = "https://github.com/tyleo/tyt"
description = "{description}"
autobins = false

[package.metadata.workspaces]
independent = true

[[bin]]
name = "{command}"
path = "src/main.rs"
required-features = ["bin"]

[dependencies]
clap = {{ version = "4.5.58", features = ["derive"] }}
ty-clap = {{ version = "{ty_clap}", optional = true }}
tyt-common = {{ version = "{tyt_common}" }}
tyt-injection = {{ version = "{tyt_injection}", optional = true }}

[features]
default = ["impl"]
impl = ["dep:tyt-injection"]
bin = ["impl", "dep:ty-clap"]
"#
    )
}

#[cfg(test)]
mod tests {
    use crate::cargo_toml_template;
    use toml_edit::DocumentMut;

    #[test]
    fn requires_ty_clap_for_the_bin_feature() {
        let text = cargo_toml_template("tyt-audio", "audio", "Audio.", "0.2.0", "0.4.0", "0.5.0");
        let manifest: DocumentMut = text.parse().unwrap();
        let dependencies = &manifest["dependencies"];

        assert_eq!(dependencies["ty-clap"]["version"].as_str(), Some("0.2.0"));
        assert_eq!(
            dependencies["tyt-common"]["version"].as_str(),
            Some("0.4.0")
        );
        assert_eq!(
            dependencies["tyt-injection"]["version"].as_str(),
            Some("0.5.0")
        );
        assert!(
            manifest["features"]["bin"]
                .to_string()
                .contains("dep:ty-clap")
        );
    }
}
