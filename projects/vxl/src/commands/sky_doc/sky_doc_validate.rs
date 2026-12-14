use crate::{Dependencies, ReadFile, Result};
use clap::Parser;
use serde::de::DeserializeOwned;
use sky_json::{
    SkyJsonFile, SkyconfigJsonFile,
    validation::{
        Result as ValidationResult, validate_sky_json_file, validate_skyconfig_json_file,
    },
};
use std::{
    io::{Error as IOError, ErrorKind},
    path::{Path, PathBuf},
};

/// Checks a `.sky.json` or `.skyconfig.json` document against its format's
/// rules for references and ranges.
#[derive(Clone, Debug, Parser)]
#[command(name = "validate")]
pub struct SkyDocValidate {
    /// The document, read as a recipe when its name ends in
    /// `.skyconfig.json` and as a baked sky when it ends in `.sky.json`.
    #[arg(value_name = "input")]
    input: PathBuf,
}

impl SkyDocValidate {
    /// Writes `valid` to standard output, or fails with the first finding.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        validate(&dependencies, &self.input)?;

        Ok(dependencies.write_stdout(b"valid\n")?)
    }
}

/// Reads the document at `input` and checks it by the format its name
/// gives.
fn validate(dependencies: &impl ReadFile, input: &Path) -> Result<()> {
    let name = (input.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or_default();

    if name.ends_with(".skyconfig.json") {
        check::<SkyconfigJsonFile>(dependencies, input, validate_skyconfig_json_file)
    } else if name.ends_with(".sky.json") {
        check::<SkyJsonFile>(dependencies, input, validate_sky_json_file)
    } else {
        Err(IOError::new(
            ErrorKind::InvalidInput,
            format!(
                "`{}` names neither a .sky.json nor a .skyconfig.json document",
                input.display()
            ),
        )
        .into())
    }
}

/// Reads, parses, and checks the document at `input` with `rules`.
fn check<T: DeserializeOwned>(
    dependencies: &impl ReadFile,
    input: &Path,
    rules: impl Fn(&T) -> ValidationResult<()>,
) -> Result<()> {
    let failed = |message: String| {
        IOError::new(
            ErrorKind::InvalidData,
            format!("`{}` {message}", input.display()),
        )
    };
    let bytes = (ReadFile::read_file(dependencies, input))
        .map_err(|error| failed(format!("failed to load: {error}")))?;
    let file: T = serde_json::from_slice(&bytes)
        .map_err(|error| failed(format!("failed to parse: {error}")))?;

    rules(&file).map_err(|error| failed(format!("is invalid: {error}")))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{DependenciesImpl, commands::sky_doc::sky_doc_validate::validate};
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn each_format_checks_by_its_name() {
        let directory = TempDir::new().unwrap();
        let sky = directory.path().join("noon.sky.json");
        let recipe = directory.path().join("noon.skyconfig.json");
        let state = r#"{ "images": [], "backgrounds": [], "sprites": [], "skies": [], "names": { "skies": {}, "sprites": {} } }"#;
        fs::write(
            &sky,
            format!(r#"{{ "version": 1, "main": {{ "runtimeState": {state} }} }}"#),
        )
        .unwrap();
        fs::write(
            &recipe,
            format!(r#"{{ "version": 2, "main": {{ "runtimeState": {state} }} }}"#),
        )
        .unwrap();

        validate(&DependenciesImpl, &sky).unwrap();

        let error = validate(&DependenciesImpl, &recipe)
            .unwrap_err()
            .to_string();
        assert!(error.contains("failed to parse"), "{error}");

        let other = directory.path().join("noon.json");
        let error = validate(&DependenciesImpl, &other).unwrap_err().to_string();
        assert!(error.contains("names neither"), "{error}");
    }
}
