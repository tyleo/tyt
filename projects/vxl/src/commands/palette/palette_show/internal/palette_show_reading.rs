use crate::CliValue;
use voxsmith::operations::palette::PaletteShowReading;

impl CliValue for PaletteShowReading {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            PaletteShowReading::Auto,
            "auto",
            "By key: a glTF vocabulary color name reads `srgb-hex`, so a shape or component \
             outside the vocabulary's standards errors and needs an explicit reading. Everything \
             else assumes `plain`",
        ),
        (
            PaletteShowReading::LinearFloat,
            "linear-float",
            "The stored linear values, `lin_srgb(...)` or `lin_srgba(...)` for a whole vector and \
             the stored float for a component",
        ),
        (
            PaletteShowReading::Plain,
            "plain",
            "The stored value as it is, arrays and text included",
        ),
        (
            PaletteShowReading::SrgbFloat,
            "srgb-float",
            "Transfer-encoded floats, `srgb(...)` or `srgba(...)` for a whole vector and the \
             encoded float for a component. Alpha passes through. A component outside `[0, 1]` \
             errors",
        ),
        (
            PaletteShowReading::SrgbHex,
            "srgb-hex",
            "Transfer-encoded 8-bit hex, `#RRGGBB` or `#RRGGBBAA` for a whole vector and the \
             two-digit hex pair for a component. Alpha quantizes raw. A component outside `[0, 1]` \
             errors",
        ),
    ];
}
