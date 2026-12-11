#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// How much of its ring a `torus` keeps: the `ring` of an
/// [`SdfjShape3d::Torus`](crate::SdfjShape3d::Torus).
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
pub enum SdfjTorusRing {
    /// The arc between two angles around the axis, in degrees.
    Arc {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        from: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to: f64,
    },

    /// The whole ring.
    // The braces make serde reject any key beside `kind`.
    Full {},
}
