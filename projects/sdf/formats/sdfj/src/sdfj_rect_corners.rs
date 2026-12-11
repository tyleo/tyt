#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// How a `rect` shapes its corners: the `corners` of an
/// [`SdfjShape2d::Rect`](crate::SdfjShape2d::Rect).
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
pub enum SdfjRectCorners {
    /// Corners cut by a straight edge that ends `leg` from each.
    Chamfer {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        leg: f64,
    },

    /// Corners rounded by `radius`. A radius of 0 keeps them square.
    Round {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,
    },
}
