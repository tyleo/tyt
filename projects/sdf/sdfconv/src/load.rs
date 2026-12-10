use crate::{
    Dependencies, Format, LoadOptions, ReadFile, ReadFormat, ReadFormatVisitor, Result, read,
};
use sdfcore::SdfMain;
use std::path::Path;

/// Reads the document at `input` into an [`SdfMain`].
pub fn load<D: Dependencies + ReadFile>(
    dependencies: &D,
    format: ReadFormat,
    input: &Path,
    options: LoadOptions,
) -> Result<SdfMain> {
    let bytes = dependencies.read_file(input)?;
    if !options.embed_fonts {
        return read(dependencies, format, &bytes);
    }

    format.with(ReadWithEmbeddedFonts {
        dependencies,
        bytes: &bytes,
        directory: input.parent().expect("an input path names a file"),
    })
}

/// The read of one format with its fonts embedded.
struct ReadWithEmbeddedFonts<'a, D> {
    dependencies: &'a D,

    bytes: &'a [u8],

    directory: &'a Path,
}

impl<D: Dependencies> ReadFormatVisitor for ReadWithEmbeddedFonts<'_, D> {
    type Output = Result<SdfMain>;

    fn visit<F: Format>(self) -> Self::Output {
        F::read_with_embedded_fonts(self.dependencies, self.bytes, self.directory)
    }
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{LoadOptions, MemoryFiles, ReadFormat, WriteFormat, load, save, test_main};
    use sdfcore::{SdfFont, SdfMain};
    use std::path::Path;

    #[test]
    fn the_fonts_embed_only_when_asked() {
        let mut state = test_main().into_state();
        state.fonts.push(SdfFont::File {
            name: "label".to_owned(),
            path: "plex.otf".to_owned(),
        });
        let main = SdfMain::new(state).unwrap();

        let memory = MemoryFiles::default();
        let input = Path::new("/no/such/directory/m.sdfj");
        save(&memory, &WriteFormat::from(ReadFormat::Sdfj), &main, input).unwrap();

        let kept = load(&memory, ReadFormat::Sdfj, input, LoadOptions::default());
        assert_eq!(kept.unwrap(), main);

        let options = LoadOptions { embed_fonts: true };
        let error = load(&memory, ReadFormat::Sdfj, input, options).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("the font `label` failed to read `/no/such/directory/plex.otf`"),
            "{error}"
        );
    }
}
