use crate::CliValue;
use voxsmith::operations::mesh_doc::MaterialMode;

impl CliValue for MaterialMode {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            MaterialMode::Auto,
            "auto",
            "Sample per-texel when the mesh carries textures, else per-primitive",
        ),
        (
            MaterialMode::PerPrimitive,
            "per-primitive",
            "One material per glTF material, read from its flat PBR factors",
        ),
        (
            MaterialMode::PerTexel,
            "per-texel",
            "Sample the material maps at each voxel's surface point",
        ),
        (
            MaterialMode::Flat,
            "flat",
            "Ignore the mesh's materials and paint the one `--fill-color`",
        ),
    ];
}
