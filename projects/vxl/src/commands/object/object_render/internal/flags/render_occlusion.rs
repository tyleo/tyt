use crate::CliValue;
use voxsmith::operations::object::RenderOcclusion;

impl CliValue for RenderOcclusion {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (RenderOcclusion::None, "none", "No occlusion"),
        (
            RenderOcclusion::Corner,
            "corner",
            "One value per face corner from the three adjacent cells",
        ),
    ];
}
