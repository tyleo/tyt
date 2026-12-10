use crate::{CreateTempDir, ReadFile, Result, RunProgram, WriteFile};
use sdfconv::sdfj::SdfjSerialization;
use sdfj_builder::{
    JavaScriptRuntime, SDFJ_BUILDER_FILES, SDFJ_BUILDER_FONTS_PATH, SDFJ_BUILDER_LIBRARIES_PATH,
    SDFJ_BUILDER_VARS_PATH,
};
use sdfj_codec::{DependenciesImpl as SdfjCodecDependencies, wrap_sdfjz};
use sdfj_sdfcore::codec::from_sdfj_bytes;
use std::{
    io::{Error as IOError, ErrorKind},
    path::Path,
};
use voxsmith::operations::sdf_doc::check_model;

/// Builds `model` under `runtime` into the document at `output`, zipped when
/// `output` takes the `.sdfjz` extension. The builder reads `libraries`, `fonts`,
/// and `vars` as JSON. A failed run or a document that fails a check leaves
/// `output` untouched.
#[expect(
    clippy::too_many_arguments,
    reason = "the run takes each builder input"
)]
pub fn run_sdfj_builder(
    dependencies: &(impl CreateTempDir + ReadFile + RunProgram + WriteFile),
    runtime: JavaScriptRuntime,
    model: &Path,
    output: &Path,
    libraries: &[u8],
    fonts: &[u8],
    vars: &[u8],
    intern: bool,
) -> Result<()> {
    let directory = dependencies.create_temp_dir()?;
    let directory = directory.path();
    for file in SDFJ_BUILDER_FILES {
        dependencies.write_file(&directory.join(file.path), file.text.as_bytes())?;
    }
    dependencies.write_file(&directory.join(SDFJ_BUILDER_LIBRARIES_PATH), libraries)?;
    dependencies.write_file(&directory.join(SDFJ_BUILDER_FONTS_PATH), fonts)?;
    dependencies.write_file(&directory.join(SDFJ_BUILDER_VARS_PATH), vars)?;

    let program = runtime.program();
    let document = directory.join("document.sdfj");
    let code = dependencies
        .run_program(program, &runtime.args(directory, model, &document, intern))
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => IOError::new(
                ErrorKind::NotFound,
                format!("the runtime `{program}` is not on the PATH"),
            ),

            _ => error,
        })?;

    let model = model.display();
    match code {
        Some(0) => {}

        Some(code) => {
            return Err(IOError::other(format!(
                "building `{model}` under `{program}` failed with exit code {code}"
            ))
            .into());
        }

        None => {
            return Err(IOError::other(format!(
                "building `{model}` under `{program}` ended on a signal"
            ))
            .into());
        }
    }

    let mut bytes = dependencies.read_file(&document)?;
    let main = from_sdfj_bytes(&SdfjCodecDependencies, &bytes).map_err(|error| {
        IOError::new(
            ErrorKind::InvalidData,
            format!("the built document breaks the sdfj format: {error}"),
        )
    })?;
    check_model(&main)?;

    let extension = output.extension().and_then(|extension| extension.to_str());
    if extension.and_then(SdfjSerialization::from_extension) == Some(SdfjSerialization::Zip) {
        bytes = wrap_sdfjz(&SdfjCodecDependencies, &bytes);
    }

    Ok(dependencies.write_file(output, &bytes)?)
}

#[cfg(test)]
mod tests {
    use crate::{
        CreateTempDir, DependenciesImpl, ReadFile, RunProgram, WriteFile,
        commands::run_sdfj_builder, sdfj_json,
    };
    use sdfj_builder::{
        JavaScriptRuntime, SDFJ_BUILDER_FILES, SDFJ_BUILDER_FONTS_PATH,
        SDFJ_BUILDER_LIBRARIES_PATH, SDFJ_BUILDER_VARS_PATH,
    };
    use sdfj_codec::{DependenciesImpl as SdfjCodecDependencies, unwrap_sdfjz};
    use serde_json::json;
    use std::{
        cell::RefCell,
        ffi::OsString,
        fs,
        io::{Error as IOError, ErrorKind, Result as IOResult},
        path::{Path, PathBuf},
    };
    use tempfile::TempDir;

    const LIBRARIES: &str = "[{\"name\":\"materials\",\"document\":{}}]";

    const FONTS: &str = "[{\"kind\":\"installed\",\"name\":\"sign\",\"font\":\"Futura\"}]";

    const VARS: &str = "{\"legs\":4}";

    /// The document a `StandIn` writes by default.
    fn document() -> String {
        sdfj_json(|_| {}) + "\n"
    }

    /// Real files and a stand-in for `node`.
    struct StandIn {
        exit: fn() -> IOResult<Option<i32>>,

        /// The document the run writes.
        document: String,

        /// The builder's directory during the last run.
        directory: RefCell<Option<PathBuf>>,
    }

    impl StandIn {
        fn new(exit: fn() -> IOResult<Option<i32>>) -> Self {
            StandIn {
                exit,
                document: document(),
                directory: RefCell::new(None),
            }
        }
    }

    impl CreateTempDir for StandIn {
        fn create_temp_dir(&self) -> IOResult<TempDir> {
            DependenciesImpl.create_temp_dir()
        }
    }

    impl ReadFile for StandIn {
        fn read_file(&self, path: &Path) -> IOResult<Vec<u8>> {
            ReadFile::read_file(&DependenciesImpl, path)
        }
    }

    impl WriteFile for StandIn {
        fn write_file(&self, path: &Path, bytes: &[u8]) -> IOResult<()> {
            WriteFile::write_file(&DependenciesImpl, path, bytes)
        }
    }

    impl RunProgram for StandIn {
        fn run_program(&self, program: &str, args: &[OsString]) -> IOResult<Option<i32>> {
            assert_eq!(program, "node");
            let [main, model, document] = args else {
                panic!("{args:?}");
            };
            assert_eq!(model, "chair.ts");

            let directory = Path::new(main).parent().unwrap().parent().unwrap();
            for file in SDFJ_BUILDER_FILES {
                let text = fs::read_to_string(directory.join(file.path)).unwrap();
                assert_eq!(text, file.text, "{}", file.path);
            }
            let libraries = fs::read_to_string(directory.join(SDFJ_BUILDER_LIBRARIES_PATH));
            assert_eq!(libraries.unwrap(), LIBRARIES);
            let fonts = fs::read_to_string(directory.join(SDFJ_BUILDER_FONTS_PATH));
            assert_eq!(fonts.unwrap(), FONTS);
            let vars = fs::read_to_string(directory.join(SDFJ_BUILDER_VARS_PATH));
            assert_eq!(vars.unwrap(), VARS);

            fs::write(document, &self.document).unwrap();
            *self.directory.borrow_mut() = Some(directory.to_owned());
            (self.exit)()
        }
    }

    fn build_chair(stand_in: &StandIn, out: &TempDir) -> Option<String> {
        build_chair_to(stand_in, &out.path().join("models/chair.sdfj"))
    }

    fn build_chair_to(stand_in: &StandIn, output: &Path) -> Option<String> {
        run_sdfj_builder(
            stand_in,
            JavaScriptRuntime::Node,
            Path::new("chair.ts"),
            output,
            LIBRARIES.as_bytes(),
            FONTS.as_bytes(),
            VARS.as_bytes(),
            true,
        )
        .err()
        .map(|error| error.to_string())
    }

    #[test]
    fn a_build_writes_the_document_and_removes_the_builder() {
        let stand_in = StandIn::new(|| Ok(Some(0)));
        let out = TempDir::new().unwrap();

        assert_eq!(build_chair(&stand_in, &out), None);

        let output = fs::read_to_string(out.path().join("models/chair.sdfj"));
        assert_eq!(output.unwrap(), document());
        assert!(!stand_in.directory.borrow().as_ref().unwrap().exists());
    }

    #[test]
    fn an_sdfjz_output_holds_the_document_zipped() {
        let stand_in = StandIn::new(|| Ok(Some(0)));
        let out = TempDir::new().unwrap();
        let output = out.path().join("models/chair.SDFJZ");

        assert_eq!(build_chair_to(&stand_in, &output), None);

        let zip = fs::read(output).unwrap();
        assert!(zip.starts_with(b"PK"));
        assert_eq!(
            unwrap_sdfjz(&SdfjCodecDependencies, &zip).unwrap(),
            document().as_bytes()
        );
    }

    #[test]
    fn a_failed_run_errors_and_writes_no_document() {
        for (exit, message) in [
            (
                (|| Ok(Some(1))) as fn() -> IOResult<Option<i32>>,
                "building `chair.ts` under `node` failed with exit code 1",
            ),
            (
                || Ok(None),
                "building `chair.ts` under `node` ended on a signal",
            ),
            (
                || Err(IOError::from(ErrorKind::NotFound)),
                "the runtime `node` is not on the PATH",
            ),
        ] {
            let out = TempDir::new().unwrap();

            assert_eq!(
                build_chair(&StandIn::new(exit), &out).as_deref(),
                Some(message)
            );
            assert!(!out.path().join("models").exists());
        }
    }

    #[test]
    fn a_document_that_fails_a_check_errors_and_writes_no_document() {
        let ball = json!({ "kind": "sphere", "center": [0, 0, 0], "radius": -1 });

        for (document, message) in [
            (
                sdfj_json(|state| state["rootNodes"] = json!([0])),
                "the built document breaks the sdfj format: root node nodes[0] is past the end of \
                 nodes",
            ),
            (
                sdfj_json(|state| state["shapes3d"] = json!([ball])),
                "shapes3d[0]: sphere radius must be above zero, not -1",
            ),
        ] {
            let stand_in = StandIn {
                document,
                ..StandIn::new(|| Ok(Some(0)))
            };
            let out = TempDir::new().unwrap();

            assert_eq!(build_chair(&stand_in, &out).as_deref(), Some(message));
            assert!(!out.path().join("models").exists());
        }
    }
}
