use crate::{
    Dependencies, Format, MeshDocumentFile, ReadFormat, Result, WriteFormat,
    gltf::{GltfWriteFormat, read_gltf, write_gltf},
};
use gltf_meshdoc::{codec::gltf_loose_uris, to_gltf_mesh_main};
use meshdoc::MeshMain;

/// glTF 2.0, the `.glb` and `.gltf` files. Both containers are one format:
/// the reader detects the container, and the write options pick it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Gltf;

impl Format for Gltf {
    type WriteOptions = GltfWriteFormat;

    const NAME: &'static str = "gltf";

    const EXTENSIONS: &'static [&'static str] = &["glb", "gltf"];

    fn read_format() -> ReadFormat {
        ReadFormat::Gltf
    }

    fn write_format(options: GltfWriteFormat) -> WriteFormat {
        WriteFormat::Gltf(options)
    }

    fn extension(options: &GltfWriteFormat) -> &'static str {
        options.container.extension()
    }

    /// The loose files the primary references by relative URI.
    fn loose_paths(primary: &[u8]) -> Result<Vec<String>> {
        Ok(gltf_loose_uris(primary)?)
    }

    fn read<D: Dependencies>(dependencies: &D, files: &[MeshDocumentFile]) -> Result<MeshMain<()>> {
        Ok(read_gltf(dependencies, files)?.take_ext().main)
    }

    fn write<D: Dependencies>(
        dependencies: &D,
        options: &GltfWriteFormat,
        main: MeshMain<()>,
    ) -> Result<Vec<MeshDocumentFile>> {
        write_gltf(dependencies, options, &to_gltf_mesh_main(main))
    }
}
