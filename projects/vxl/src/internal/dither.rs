use crate::CliValue;
use voxsmith::utilities::Dither;

impl CliValue for Dither {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            Dither::None,
            "none",
            "No diffusion; snap each sample to its representative",
        ),
        (
            Dither::FloydSteinberg,
            "floyd-steinberg",
            "Floyd-Steinberg diffusion in 3D voxel order",
        ),
        (
            Dither::Ordered,
            "ordered",
            "Ordered, threshold-matrix dithering",
        ),
    ];
}
