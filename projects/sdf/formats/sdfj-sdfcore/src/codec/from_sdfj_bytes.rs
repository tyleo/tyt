use crate::{Result, from_sdfj_file};
use sdfcore::SdfMain;
use sdfj_codec::{DecodeSdfjJson, Inflate, from_sdfj_or_sdfjz_file_bytes};

/// Loads a `.sdfj` or `.sdfjz` document into an [`SdfMain`], the bytes form
/// of [`from_sdfj_file()`]. The container form is detected from the leading
/// bytes.
pub fn from_sdfj_bytes<D: DecodeSdfjJson + Inflate>(
    dependencies: &D,
    bytes: &[u8],
) -> Result<SdfMain> {
    from_sdfj_file(&from_sdfj_or_sdfjz_file_bytes(dependencies, bytes)?)
}
