#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a `bricks` or `cells` pattern fills between its pieces: the `border`
/// of an [`SdfjPattern`](crate::SdfjPattern).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SdfjBorder {
    /// No seam.
    // The braces make serde reject any key beside `kind`.
    None {},

    /// A seam `width` wide of the material at this index into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    Seam {
        material: usize,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,
    },
}
