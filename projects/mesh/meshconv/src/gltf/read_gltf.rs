use crate::{Dependencies, MeshDocumentFile, Result};
use gltf_meshdoc::{GltfMeshMain, codec::from_gltf_bytes};

/// Decodes a document's files: the primary, resolving the loose files beside
/// it by their relative paths.
pub fn read_gltf<D: Dependencies>(
    dependencies: &D,
    files: &[MeshDocumentFile],
) -> Result<GltfMeshMain> {
    let loose_files = MeshDocumentFile::loose_files(files)
        .map(|(path, bytes)| (path.to_owned(), bytes.to_vec()))
        .collect();

    Ok(from_gltf_bytes(
        dependencies.gltf(),
        MeshDocumentFile::primary_bytes(files)?,
        loose_files,
    )?)
}
