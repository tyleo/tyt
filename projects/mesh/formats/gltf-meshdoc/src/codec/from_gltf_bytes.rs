use crate::{
    DecodeBase64, GltfFile, GltfMeshMain, Result, codec::parse_gltf_bytes, from_gltf_file,
};
use std::collections::BTreeMap;

/// Loads the bytes of a `.gltf` or `.glb` file through `dependencies` into a
/// [`GltfMeshMain`], the bytes form of [`from_gltf_file()`]. The container is
/// detected from the leading bytes. `loose_files` holds the files beside the
/// primary, keyed by the relative URI the primary references them by, which
/// [`gltf_loose_uris`](crate::codec::gltf_loose_uris()) lists.
pub fn from_gltf_bytes<D: DecodeBase64>(
    dependencies: &D,
    bytes: &[u8],
    loose_files: BTreeMap<String, Vec<u8>>,
) -> Result<GltfMeshMain> {
    let (root, blob) = parse_gltf_bytes(bytes)?;

    from_gltf_file(
        dependencies,
        &GltfFile {
            root,
            blob: blob.map(<[u8]>::to_vec),
            loose_files,
        },
    )
}
