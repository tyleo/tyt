use crate::CliValue;
use voxsmith::operations::palette::PaletteShowLayout;

impl CliValue for PaletteShowLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            PaletteShowLayout::BoxHierarchy,
            "box-hierarchy",
            "The value collections as a box-glyph tree of palettes, properties, and components, \
             each value collection's values inline on its node",
        ),
        (
            PaletteShowLayout::BoxTables,
            "box-tables",
            "The value collections as box-glyph tables led by a `#` column of 0-based material \
             indices, each section headed by a bare full-path line; `--table-shape` picks the \
             shape and the label mode stays `concat`",
        ),
        (
            PaletteShowLayout::JsonCompact,
            "json-compact",
            "The value collection tree as compact, single-line JSON records",
        ),
        (
            PaletteShowLayout::JsonPretty,
            "json-pretty",
            "The value collection tree as pretty-printed, multi-line JSON records",
        ),
        (
            PaletteShowLayout::MdTables,
            "md-tables",
            "The value collections as aligned Markdown tables led by a `#` column of 0-based \
             material indices; `--table-shape` picks per-palette tables under headings or one flat \
             comparison table",
        ),
        (
            PaletteShowLayout::TextColumns,
            "text-columns",
            "Each value collection as its own column beneath its label, padded to a common width",
        ),
        (
            PaletteShowLayout::TextRows,
            "text-rows",
            "Each value collection on one row, separated by a blank line, under labels padded to \
             the longest so each row's first value aligns. Swatch cells abut into a strip; other \
             formats put one space between cells",
        ),
    ];
}
