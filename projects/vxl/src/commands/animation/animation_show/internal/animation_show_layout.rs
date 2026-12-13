use crate::CliValue;
use voxsmith::operations::animation::AnimationShowLayout;

impl CliValue for AnimationShowLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            AnimationShowLayout::BoxHierarchy,
            "box-hierarchy",
            "A box-glyph tree, one branch per clip",
        ),
        (
            AnimationShowLayout::JsonCompact,
            "json-compact",
            "Compact, single-line JSON",
        ),
        (
            AnimationShowLayout::JsonPretty,
            "json-pretty",
            "Pretty-printed, multi-line JSON",
        ),
    ];
}
