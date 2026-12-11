use crate::CliValue;
use voxsmith::operations::object::Transfer;

impl CliValue for Transfer {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (Transfer::Linear, "linear", "No transfer"),
        (
            Transfer::Srgb,
            "srgb",
            "The sRGB transfer, for an image a viewer reads as color",
        ),
    ];
}
