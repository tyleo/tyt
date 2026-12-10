/// What a `spline` makes of its curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SdfSplineCurve {
    /// An outline closed back to the first point.
    Closed,

    /// An open line `width` across.
    Open { width: f64 },
}
