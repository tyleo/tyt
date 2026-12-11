use crate::{
    Dependencies, MeshDocumentFile, Result,
    ext::{FormatExt, MeshconvMeshMain, box_ext},
    gltf::{Gltf, GltfWriteFormat, read_gltf, write_gltf},
};
use gltf_meshdoc::{GltfExt, to_gltf_mesh_main};
use meshdoc::TakenExt;

impl FormatExt for Gltf {
    fn read_with_ext<D: Dependencies>(
        dependencies: &D,
        files: &[MeshDocumentFile],
    ) -> Result<MeshconvMeshMain> {
        Ok(box_ext(read_gltf(dependencies, files)?))
    }

    fn write_with_ext<D: Dependencies>(
        dependencies: &D,
        options: &GltfWriteFormat,
        main: MeshconvMeshMain,
    ) -> Result<Vec<MeshDocumentFile>> {
        let TakenExt { main, ext } = main.take_ext();

        let main = match ext.downcast_ref::<GltfExt>() {
            Some(ext) => main.put_ext(ext.clone()),
            None => to_gltf_mesh_main(main),
        };

        write_gltf(dependencies, options, &main)
    }
}
