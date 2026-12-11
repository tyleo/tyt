use crate::CliValue;
use voxsmith::utilities::PropertyInterpretation;

impl CliValue for PropertyInterpretation {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            PropertyInterpretation::Auto,
            "auto",
            "`baseColor` and `emissiveColor` as `linear-color`, any other property as `numeric`",
        ),
        (
            PropertyInterpretation::LinearColor,
            "linear-color",
            "A three- or four-float vector of linear light",
        ),
        (
            PropertyInterpretation::SrgbColor,
            "srgb-color",
            "A three- or four-float vector of sRGB-encoded color",
        ),
        (
            PropertyInterpretation::Numeric,
            "numeric",
            "Raw components of any float, int, or vector",
        ),
    ];
}
