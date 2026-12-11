use crate::CliValue;
use voxsmith::operations::object::Method;

impl CliValue for Method {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            Method::Culled,
            "culled",
            "One unmerged quad per solid-empty boundary face",
        ),
        (
            Method::Greedy,
            "greedy",
            "Coplanar faces merged into the fewest quads the run's values allow",
        ),
        (
            Method::Naive,
            "naive",
            "All six faces of every solid voxel, hidden interior faces included",
        ),
    ];
}
