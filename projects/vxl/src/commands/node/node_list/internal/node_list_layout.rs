use crate::CliValue;
use voxsmith::operations::node::NodeListLayout;

impl CliValue for NodeListLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            NodeListLayout::BoxHierarchy,
            "box-hierarchy",
            "The scene graph as a box-glyph tree, each entity's tag and view rows inline on its \
             nodes",
        ),
        (
            NodeListLayout::JsonCompact,
            "json-compact",
            "The scene graph as compact, single-line JSON records",
        ),
        (
            NodeListLayout::JsonPretty,
            "json-pretty",
            "The scene graph as pretty-printed, multi-line JSON records",
        ),
    ];
}
