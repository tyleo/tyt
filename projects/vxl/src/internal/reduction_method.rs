use crate::CliValue;
use voxsmith::utilities::ReductionMethod;

impl CliValue for ReductionMethod {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            ReductionMethod::MedianCut,
            "median-cut",
            "Recursively split the widest box of points at its median",
        ),
        (
            ReductionMethod::Octree,
            "octree",
            "Cluster through an octree over 3D points",
        ),
        (
            ReductionMethod::Kmeans,
            "kmeans",
            "Iteratively refine k clusters by nearest centroid",
        ),
    ];
}
