use crate::CliValue;
use voxsmith::operations::object::RenderReflections;

impl CliValue for RenderReflections {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            RenderReflections::Hemisphere,
            "hemisphere",
            "The rig's hemisphere lights, even under a sky",
        ),
        (RenderReflections::Sky, "sky", "The run's sky"),
    ];
}
