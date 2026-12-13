#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// How a track moves between keys.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "UPPERCASE"))]
pub enum VoxjInterpolation {
    /// `"STEP"`: holds each key until the next.
    Step,

    /// `"LINEAR"`: blends straight between keys.
    Linear,

    /// `"CUBICSPLINE"`: blends along a cubic spline. Each key holds three
    /// values: an in-tangent, the value, and an out-tangent.
    CubicSpline,
}
