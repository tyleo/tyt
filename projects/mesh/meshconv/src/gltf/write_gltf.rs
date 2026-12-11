use crate::{
    Dependencies, MeshDocumentFile, Result,
    gltf::{GltfContainer, GltfWriteFormat},
};
use gltf_meshdoc::{
    GltfMeshMain,
    codec::{to_glb_bytes, to_gltf_bytes},
};

/// Encodes `main` in the container `options` picks, as a document's files:
/// the primary, then each loose file at its relative path.
pub fn write_gltf<D: Dependencies>(
    dependencies: &D,
    options: &GltfWriteFormat,
    main: &GltfMeshMain,
) -> Result<Vec<MeshDocumentFile>> {
    let bytes = match options.container {
        GltfContainer::Glb => to_glb_bytes(dependencies.gltf(), main, &options.options)?,
        GltfContainer::Gltf => to_gltf_bytes(dependencies.gltf(), main, &options.options)?,
    };

    let mut files = vec![MeshDocumentFile::primary(bytes.primary)];

    files.extend(
        bytes
            .loose_files
            .into_iter()
            .map(|(path, bytes)| MeshDocumentFile::new(path, bytes)),
    );

    Ok(files)
}
