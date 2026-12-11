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
