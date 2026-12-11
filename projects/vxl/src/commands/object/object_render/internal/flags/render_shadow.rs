use crate::CliValue;
use voxsmith::operations::object::RenderShadow;

impl CliValue for RenderShadow {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (RenderShadow::None, "none", "No shadow"),
        (
            RenderShadow::PerPixel,
            "per-pixel",
            "One shadow ray per pixel, a crisp edge across faces",
        ),
        (
            RenderShadow::PerFace,
            "per-face",
            "One shadow ray per face, a crisp staircase",
        ),
        (
            RenderShadow::PerCorner,
            "per-corner",
            "One shadow ray per face corner, blended, a soft staircase",
        ),
    ];
}
