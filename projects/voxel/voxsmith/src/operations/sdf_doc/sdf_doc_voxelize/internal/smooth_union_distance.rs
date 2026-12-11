/// The quadratic smooth minimum of the distances `a` and `b`, whose fillet
/// reaches `radius` along each surface.
pub fn smooth_union_distance(a: f64, b: f64, radius: f64) -> f64 {
    let h = (radius - (a - b).abs()).max(0.0) / radius;
    a.min(b) - h * h * radius / 4.0
}
