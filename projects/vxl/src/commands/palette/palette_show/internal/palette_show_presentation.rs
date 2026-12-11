use crate::CliValue;
use voxsmith::operations::palette::PaletteShowPresentation;

impl CliValue for PaletteShowPresentation {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            PaletteShowPresentation::Auto,
            "auto",
            "A swatch beside the text for a whole color, else bare text",
        ),
        (
            PaletteShowPresentation::Swatch,
            "swatch",
            "Swatches alone, with no value text",
        ),
        (
            PaletteShowPresentation::SwatchValue,
            "swatch-value",
            "Each swatch followed by its value text",
        ),
        (
            PaletteShowPresentation::Value,
            "value",
            "Value text alone, one per line",
        ),
    ];
}
