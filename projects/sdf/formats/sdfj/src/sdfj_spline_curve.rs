#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a `spline` makes of its curve: the `curve` of an
/// [`SdfjShape2d::Spline`](crate::SdfjShape2d::Spline).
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
pub enum SdfjSplineCurve {
    /// An outline closed back to the first point.
    // The braces make serde reject any key beside `kind`.
    Closed {},

    /// An open line `width` across.
    Open {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,
    },
}
