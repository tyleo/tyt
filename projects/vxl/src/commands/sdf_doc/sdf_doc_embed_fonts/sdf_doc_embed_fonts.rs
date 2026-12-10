use crate::{Dependencies, Result, WriteFile};
use clap::Parser;
use sdfconv::{
    Dependencies as SdfconvDependencies, LoadOptions, ReadFile as SdfReadFile, ReadFormat,
    WriteFormat, load, sdfj::SdfjSerialization, write,
};
use std::path::{Path, PathBuf};
use voxsmith::operations::sdf_doc::check_model;

/// Embeds the fonts an `.sdfj` document reads from font files and installed
/// faces, so the document voxelizes on a machine without them.
#[derive(Clone, Debug, Parser)]
#[command(name = "embed-fonts")]
pub struct SdfDocEmbedFonts {
    /// The input `.sdfj` or `.sdfjz` document. A relative font file path
    /// resolves against the document's directory.
    #[arg(value_name = "input")]
    input: PathBuf,

    /// The output `.sdfj` or `.sdfjz` document to write. Defaults to the input
    /// path, which rewrites the document in place. An `.sdfjz` path writes the
    /// document zipped.
    #[arg(value_name = "output")]
    output: Option<PathBuf>,
}

impl SdfDocEmbedFonts {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let output = self.output.as_ref().unwrap_or(&self.input);

        embed_fonts(&dependencies, &self.input, output)
    }
}

/// Writes the document at `input` to `output` with its fonts embedded. A font
/// that fails to embed or a document that fails a check leaves `output`
/// untouched.
fn embed_fonts(
    dependencies: &(impl SdfconvDependencies + SdfReadFile + WriteFile),
    input: &Path,
    output: &Path,
) -> Result<()> {
    let options = LoadOptions { embed_fonts: true };
    let main = load(dependencies, ReadFormat::Sdfj, input, options)?;
    check_model(&main)?;

    let extension = output.extension().and_then(|extension| extension.to_str());
    let serialization = extension
        .and_then(SdfjSerialization::from_extension)
        .unwrap_or_default();
    let bytes = write(dependencies, &WriteFormat::Sdfj(serialization), &main)?;

    Ok(dependencies.write_file(output, &bytes)?)
}

#[cfg(test)]
mod tests {
    use crate::{
        DependenciesImpl, commands::sdf_doc::sdf_doc_embed_fonts::sdf_doc_embed_fonts::embed_fonts,
        sdfj_json,
    };
    use sdfj_codec::{DependenciesImpl as SdfjCodecDependencies, unwrap_sdfjz};
    use serde_json::{Value, json};
    use std::fs;
    use tempfile::TempDir;

    /// A document holding `fonts`, pretty-printed.
    fn document(fonts: Value) -> String {
        let json = sdfj_json(|state| state["fonts"] = fonts);

        serde_json::to_string_pretty(&serde_json::from_str::<Value>(&json).unwrap()).unwrap()
    }

    fn embedded() -> Value {
        json!([{
            "kind": "embedded",
            "name": "sign",
            "data": { "unitsPerEm": 1000.0, "capHeight": 700.0, "glyphs": {}, "kerning": {} },
        }])
    }

    /// The compact form the command writes for a document holding `fonts`.
    fn written(fonts: Value) -> String {
        sdfj_json(|state| state["fonts"] = fonts) + "\n"
    }

    #[test]
    fn a_document_writes_to_its_output_compact_or_zipped() {
        let directory = TempDir::new().unwrap();
        let input = directory.path().join("sign.sdfj");
        fs::write(&input, document(embedded())).unwrap();

        let output = directory.path().join("out/sign.sdfj");
        embed_fonts(&DependenciesImpl, &input, &output).unwrap();
        assert_eq!(fs::read_to_string(&output).unwrap(), written(embedded()));
        assert_eq!(fs::read_to_string(&input).unwrap(), document(embedded()));

        let zipped = directory.path().join("out/sign.sdfjz");
        embed_fonts(&DependenciesImpl, &input, &zipped).unwrap();
        assert_eq!(
            unwrap_sdfjz(&SdfjCodecDependencies, &fs::read(zipped).unwrap()).unwrap(),
            written(embedded()).as_bytes()
        );

        embed_fonts(&DependenciesImpl, &input, &input).unwrap();
        assert_eq!(fs::read_to_string(&input).unwrap(), written(embedded()));
    }

    #[test]
    fn a_font_that_fails_to_embed_errors_and_writes_no_document() {
        let directory = TempDir::new().unwrap();
        let input = directory.path().join("sign.sdfj");
        let fonts = json!([{ "kind": "file", "name": "label", "path": "fonts/plex.otf" }]);
        fs::write(&input, document(fonts)).unwrap();
        let output = directory.path().join("out/sign.sdfj");

        let error = embed_fonts(&DependenciesImpl, &input, &output).unwrap_err();

        let font = directory.path().join("fonts/plex.otf");
        assert!(
            error.to_string().starts_with(&format!(
                "the font `label` failed to read `{}`",
                font.display()
            )),
            "{error}"
        );
        assert!(!output.exists());
    }

    #[test]
    fn a_document_that_fails_a_check_errors_and_writes_no_document() {
        let directory = TempDir::new().unwrap();
        let input = directory.path().join("ball.sdfj");
        let ball = json!({ "kind": "sphere", "center": [0, 0, 0], "radius": -1 });
        fs::write(&input, sdfj_json(|state| state["shapes3d"] = json!([ball]))).unwrap();
        let output = directory.path().join("out/ball.sdfj");

        let error = embed_fonts(&DependenciesImpl, &input, &output).unwrap_err();

        assert_eq!(
            error.to_string(),
            "shapes3d[0]: sphere radius must be above zero, not -1"
        );
        assert!(!output.exists());
    }
}
