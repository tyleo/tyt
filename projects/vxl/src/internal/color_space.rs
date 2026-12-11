use crate::CliValue;
use voxsmith::utilities::ColorSpace;

impl CliValue for ColorSpace {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (ColorSpace::Oklab, "oklab", "Oklab perceptual distance"),
        (ColorSpace::Lab, "lab", "CIELAB distance"),
        (ColorSpace::Srgb, "srgb", "sRGB distance"),
    ];
}
