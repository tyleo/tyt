/// How a track moves between keys, as glTF defines it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VoxInterpolation {
    /// Holds each key until the next.
    Step,

    /// Blends straight between keys. A rotation blends by spherical linear
    /// interpolation.
    Linear,

    /// Blends along a cubic Hermite spline. Each key holds three values: an
    /// in-tangent, the value, and an out-tangent.
    CubicSpline,
}
