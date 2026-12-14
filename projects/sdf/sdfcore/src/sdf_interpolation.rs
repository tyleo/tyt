/// How a track moves between keys, as glTF defines it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SdfInterpolation {
    /// Holds each key until the next.
    Step,

    /// Blends straight between keys.
    Linear,

    /// Blends along a cubic Hermite spline. Each key holds three values: an
    /// in-tangent, the value, and an out-tangent.
    CubicSpline,
}
