use crate::CliValue;
use voxsmith::operations::vox_doc::VoxDocShowLayout;

impl CliValue for VoxDocShowLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            VoxDocShowLayout::BoxTables,
            "box-tables",
            "A file-name line over `document`, `palettes`, and `objects` box-glyph record tables",
        ),
        (
            VoxDocShowLayout::JsonCompact,
            "json-compact",
            "Compact, single-line JSON",
        ),
        (
            VoxDocShowLayout::JsonPretty,
            "json-pretty",
            "Pretty-printed, multi-line JSON",
        ),
        (
            VoxDocShowLayout::MdTables,
            "md-tables",
            "A file-name heading over `Document`, `Palettes`, and `Objects` record tables",
        ),
    ];
}
