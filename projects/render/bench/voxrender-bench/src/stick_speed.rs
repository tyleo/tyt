/// A stick's travel from its center that reads as none.
const DEAD: f32 = 0.15;

/// The speed a stick or a trigger at `value` asks of a
/// [`ModelGallery`](crate::ModelGallery), each from -1 to 1. The speed grows
/// as the value's square, which keeps slow moves fine.
pub fn stick_speed(value: f32) -> f32 {
    if value.abs() < DEAD {
        0.0
    } else {
        value * value.abs()
    }
}

#[cfg(test)]
mod tests {
    use crate::stick_speed;

    #[test]
    fn a_stick_rests_near_its_center_and_speeds_up_as_its_square() {
        assert_eq!(stick_speed(0.1), 0.0);
        assert_eq!(stick_speed(-0.1), 0.0);
        assert_eq!(stick_speed(0.5), 0.25);
        assert_eq!(stick_speed(-0.5), -0.25);
        assert_eq!(stick_speed(1.0), 1.0);
    }
}
