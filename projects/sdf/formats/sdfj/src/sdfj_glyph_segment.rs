#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A segment of a glyph contour, from where the previous segment ends. `kind`
/// holds the curve.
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
pub enum SdfjGlyphSegment {
    /// A cubic curve through `control1` and `control2` to `to`.
    Cubic {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        control1: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        control2: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to: [f64; 2],
    },

    /// A line to `to`.
    Line {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to: [f64; 2],
    },

    /// A quadratic curve through `control` to `to`.
    Quadratic {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        control: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to: [f64; 2],
    },
}
