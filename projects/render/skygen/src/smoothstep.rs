/// GLSL's `smoothstep`: `0` up to `low`, `1` from `high`, and a smooth
/// curve between.
pub fn smoothstep(low: f64, high: f64, x: f64) -> f64 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}
