/// The cubic Hermite curve from `start` to `end` at `fraction` of the way,
/// leaving `start` with slope `start_slope` and reaching `end` with slope
/// `end_slope`. Slopes count change per whole stretch.
pub fn hermite_value(start: f64, start_slope: f64, end: f64, end_slope: f64, fraction: f64) -> f64 {
    let square = fraction * fraction;

    let cube = square * fraction;

    (2.0 * cube - 3.0 * square + 1.0) * start
        + (cube - 2.0 * square + fraction) * start_slope
        + (3.0 * square - 2.0 * cube) * end
        + (cube - square) * end_slope
}
