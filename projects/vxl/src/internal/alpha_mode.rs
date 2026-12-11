use crate::CliValue;
use voxsmith::utilities::AlphaMode;

impl CliValue for AlphaMode {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            AlphaMode::Partition,
            "partition",
            "Merge materials only when their alpha matches exactly",
        ),
        (
            AlphaMode::Distance,
            "distance",
            "Alpha adds a fourth clustering coordinate",
        ),
        (
            AlphaMode::Ignore,
            "ignore",
            "Alpha stays out; a merged voxel takes its representative's",
        ),
    ];
}
