use crate::{FACE_BASES, Vector};

/// The direction through the point `x` and `y` of `face`, each running from
/// `0` at the left or top edge to `1` at the right or bottom.
pub fn face_direction(face: usize, x: f64, y: f64) -> Vector {
    let [forward, right, up] = FACE_BASES[face];

    forward
        .plus(right, 2.0 * x - 1.0)
        .plus(up, 1.0 - 2.0 * y)
        .normalized()
}
