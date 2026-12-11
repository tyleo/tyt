use crate::CliValue;
use voxsmith::utilities::FillMode;

impl CliValue for FillMode {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (FillMode::Solid, "solid", "Fill the body's whole volume"),
        (
            FillMode::Surface,
            "surface",
            "Keep only a hollow shell of the voxels on the body's surface",
        ),
    ];
}
