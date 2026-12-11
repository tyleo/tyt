use crate::CliValue;
use voxsmith::operations::palette::PaletteListLayout;

impl CliValue for PaletteListLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            PaletteListLayout::BoxHierarchy,
            "box-hierarchy",
            "A box-glyph tree, one branch per palette",
        ),
        (
            PaletteListLayout::BoxTables,
            "box-tables",
            "A `palettes` line over one aligned box-glyph record table, one row per palette",
        ),
        (
            PaletteListLayout::JsonCompact,
            "json-compact",
            "Compact, single-line JSON",
        ),
        (
            PaletteListLayout::JsonPretty,
            "json-pretty",
            "Pretty-printed, multi-line JSON",
        ),
        (
            PaletteListLayout::MdTables,
            "md-tables",
            "A `# palettes` heading over one aligned record table, one row per palette",
        ),
    ];
}
