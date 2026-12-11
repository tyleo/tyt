use crate::CliValue;
use voxsmith::operations::palette::PaletteShowLabel;

impl CliValue for PaletteShowLabel {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (PaletteShowLabel::None, "none", "No labels"),
        (
            PaletteShowLabel::Concat,
            "concat",
            "Full dot-joined paths, like `0.\"baseColor\".a`",
        ),
        (
            PaletteShowLabel::Header,
            "header",
            "Nested Markdown headings over value collections labeled by their leaf segment alone",
        ),
    ];
}
