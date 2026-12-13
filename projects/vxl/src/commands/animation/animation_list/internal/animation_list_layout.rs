use crate::CliValue;
use voxsmith::operations::animation::AnimationListLayout;

impl CliValue for AnimationListLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            AnimationListLayout::BoxHierarchy,
            "box-hierarchy",
            "A box-glyph tree, one branch per clip",
        ),
        (
            AnimationListLayout::BoxTables,
            "box-tables",
            "An `animations` line over one aligned box-glyph record table, one row per clip",
        ),
        (
            AnimationListLayout::JsonCompact,
            "json-compact",
            "Compact, single-line JSON",
        ),
        (
            AnimationListLayout::JsonPretty,
            "json-pretty",
            "Pretty-printed, multi-line JSON",
        ),
        (
            AnimationListLayout::MdTables,
            "md-tables",
            "A `# animations` heading over one aligned record table, one row per clip",
        ),
    ];
}
