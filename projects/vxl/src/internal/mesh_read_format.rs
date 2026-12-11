use crate::CliValue;
use meshconv::ReadFormat;

impl CliValue for ReadFormat {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[(
        ReadFormat::Gltf,
        "gltf",
        "glTF 2.0, the `.glb` and `.gltf` files",
    )];
}
