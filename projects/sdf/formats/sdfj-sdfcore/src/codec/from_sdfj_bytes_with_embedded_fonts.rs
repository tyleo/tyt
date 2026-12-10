use crate::{Result, from_sdfj_file};
use sdfcore::SdfMain;
use sdfj_codec::{
    DecodeFont, DecodeSdfjJson, FindInstalledFont, Inflate, ReadFontFile, embed_sdfj_fonts,
    from_sdfj_or_sdfjz_file_bytes,
};
use std::path::Path;

/// Loads a `.sdfj` or `.sdfjz` document into an [`SdfMain`] with each `file`
/// and `installed` font embedded. A `file` font's path resolves against
/// `directory`, the document's directory.
pub fn from_sdfj_bytes_with_embedded_fonts<
    D: DecodeFont + DecodeSdfjJson + FindInstalledFont + Inflate + ReadFontFile,
>(
    dependencies: &D,
    bytes: &[u8],
    directory: &Path,
) -> Result<SdfMain> {
    let file = from_sdfj_or_sdfjz_file_bytes(dependencies, bytes)?;

    from_sdfj_file(&embed_sdfj_fonts(dependencies, file, directory)?)
}

#[cfg(test)]
mod tests {
    use crate::{
        CHAIR_SDFJ, EVERY_KIND_SDFJ, Error,
        codec::{from_sdfj_bytes, from_sdfj_bytes_with_embedded_fonts},
    };
    use sdfj_codec::DependenciesImpl;
    use std::path::Path;

    #[test]
    fn a_document_with_no_font_to_embed_loads_as_written() {
        let chair = CHAIR_SDFJ.as_bytes();

        assert_eq!(
            from_sdfj_bytes_with_embedded_fonts(&DependenciesImpl, chair, Path::new(".")).unwrap(),
            from_sdfj_bytes(&DependenciesImpl, chair).unwrap()
        );
    }

    #[test]
    fn a_font_that_fails_to_load_errors_in_the_codec() {
        let error = from_sdfj_bytes_with_embedded_fonts(
            &DependenciesImpl,
            EVERY_KIND_SDFJ.as_bytes(),
            Path::new("/no/such/directory"),
        )
        .unwrap_err();

        assert!(matches!(error, Error::Codec(_)));
        assert!(
            error
                .to_string()
                .starts_with("the font `small` failed to read"),
            "{error}"
        );
    }
}
