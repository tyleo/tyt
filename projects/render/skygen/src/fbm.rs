use crate::hash;

/// Fractal value noise at `p` over `octaves` octaves, from `0` to `1`.
pub fn fbm([mut x, mut y]: [f64; 2], octaves: u32) -> f64 {
    let (mut sum, mut amplitude) = (0.0, 0.5);

    for _ in 0..octaves {
        sum += amplitude * value_noise(x, y);
        (x, y) = (1.6 * x - 1.2 * y, 1.2 * x + 1.6 * y);
        amplitude *= 0.5;
    }

    sum / (1.0 - libm::pow(0.5, f64::from(octaves)))
}

/// Value noise at `x` and `y`: hashes at the corners of the unit square
/// holding the point, blended smoothly.
fn value_noise(x: f64, y: f64) -> f64 {
    let (cell_x, cell_y) = (x.floor(), y.floor());
    let (fx, fy) = (x - cell_x, y - cell_y);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let corner = |dx: f64, dy: f64| hash([cell_x + dx, cell_y + dy]);
    let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;

    mix(
        mix(corner(0.0, 0.0), corner(1.0, 0.0), ux),
        mix(corner(0.0, 1.0), corner(1.0, 1.0), ux),
        uy,
    )
}
