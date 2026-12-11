use crate::CliValue;
use voxconv::voxj::VoxjSerialization;

impl CliValue for VoxjSerialization {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (VoxjSerialization::Compact, "json", "Compact `.voxj` JSON"),
        (
            VoxjSerialization::Zip,
            "zip",
            "Compressed `.voxjz` zip archive",
        ),
        (
            VoxjSerialization::Pretty,
            "pretty",
            "Pretty-printed `.voxj` JSON",
        ),
    ];
}
