use crate::{
    Result,
    codec::{is_glb, parse_glb},
};
use gltf::{Error as GltfError, json::Root};

/// The JSON root of the bytes of a `.gltf` or `.glb` file, and a GLB's `BIN`
/// chunk. The container is detected from the leading bytes.
pub fn parse_gltf_bytes(bytes: &[u8]) -> Result<(Root, Option<&[u8]>)> {
    let (json, blob) = if is_glb(bytes) {
        parse_glb(bytes)?
    } else {
        (bytes, None)
    };

    Ok((
        Root::from_slice(json).map_err(GltfError::Deserialize)?,
        blob,
    ))
}
