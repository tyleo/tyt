use crate::CliValue;
use voxsmith::operations::object::ArrayDomain;

impl CliValue for ArrayDomain {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (ArrayDomain::Corner, "corner", "One entry per face corner"),
        (ArrayDomain::Face, "face", "One entry per emitted face"),
        (ArrayDomain::Swatch, "swatch", "One entry per swatch"),
        (ArrayDomain::Voxel, "voxel", "One entry per solid voxel"),
    ];
}
