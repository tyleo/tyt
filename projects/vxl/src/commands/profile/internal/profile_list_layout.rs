use crate::CliValue;
use voxsmith::operations::profile::ProfileListLayout;

impl CliValue for ProfileListLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            ProfileListLayout::BoxHierarchy,
            "box-hierarchy",
            "A box-glyph tree, one branch per origin over its profiles",
        ),
        (
            ProfileListLayout::BoxTables,
            "box-tables",
            "One box-glyph table, a column per origin over its profiles",
        ),
        (
            ProfileListLayout::JsonCompact,
            "json-compact",
            "Compact, single-line JSON",
        ),
        (
            ProfileListLayout::JsonPretty,
            "json-pretty",
            "Pretty-printed, multi-line JSON",
        ),
        (
            ProfileListLayout::MdLists,
            "md-lists",
            "A `# profiles` heading over one section per origin, each a numbered Markdown list of \
             its profiles",
        ),
        (
            ProfileListLayout::MdTables,
            "md-tables",
            "One Markdown table, a column per origin over its profiles",
        ),
        (
            ProfileListLayout::TextRows,
            "text-rows",
            "One row per origin, its profiles beside it",
        ),
    ];
}
