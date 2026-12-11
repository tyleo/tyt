use crate::CliValue;
use meshconv::gltf::GltfContainer;

impl CliValue for GltfContainer {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (GltfContainer::Glb, "glb", "glTF binary, the `.glb` file"),
        (GltfContainer::Gltf, "gltf", "glTF text, the `.gltf` file"),
    ];
}
