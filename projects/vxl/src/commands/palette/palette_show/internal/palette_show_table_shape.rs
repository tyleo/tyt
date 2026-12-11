use crate::CliValue;
use voxsmith::operations::palette::PaletteShowTableShape;

impl CliValue for PaletteShowTableShape {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            PaletteShowTableShape::Nested,
            "nested",
            "One table per palette group, under nested headings",
        ),
        (
            PaletteShowTableShape::Flat,
            "flat",
            "One table over every value collection, the cross-palette comparison view",
        ),
        (
            PaletteShowTableShape::Records,
            "records",
            "One row per property under each palette's heading, component values in relative-path \
             columns",
        ),
    ];
}
