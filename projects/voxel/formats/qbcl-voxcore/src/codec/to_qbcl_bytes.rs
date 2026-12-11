use crate::{QbclVoxMain, Result, to_qbcl_file};
use qbcl_codec::{CompressZlib, qbcl::to_qbcl_file_bytes};

/// Writes a [`QbclVoxMain`] and its ext to the bytes of a Qubicle Construction
/// Library `.qbcl` file through `dependencies`, the bytes form of
/// [`to_qbcl_file()`] and the inverse of
/// [`from_qbcl_bytes`](crate::codec::from_qbcl_bytes()).
pub fn to_qbcl_bytes<D: CompressZlib>(dependencies: &D, main: &QbclVoxMain) -> Result<Vec<u8>> {
    let file = to_qbcl_file(main)?;

    Ok(to_qbcl_file_bytes(dependencies, &file)?)
}
