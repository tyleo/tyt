use ty_math::{TyQuaternionF64, TyVector3F64};

/// The step a head takes in its tracking space for a push `ahead` and a
/// push `across` to its right, as its x, y, and z. `rotation` turns the
/// head as [`HeadsetEye::rotation`](crate::HeadsetEye::rotation) does. A
/// push ahead follows the head's line of sight, up or down with it. A push
/// across stays level and square to that line, however the head rolls.
pub fn look_step(rotation: [f32; 4], across: f32, ahead: f32) -> [f32; 3] {
    let rotation = TyQuaternionF64::from_array(rotation.map(f64::from));
    let sight = rotation * -TyVector3F64::Z;
    let level = sight.cross(TyVector3F64::Y);

    // A head that looks straight up or down has no level line square to
    // its sight, and its own right stands in.
    let right = if level.length_squared() > 1.0e-6 {
        level.normalize()
    } else {
        let right = rotation * TyVector3F64::X;

        TyVector3F64::new(right.x, 0.0, right.z).normalize_or_zero()
    };

    (sight * f64::from(ahead) + right * f64::from(across))
        .to_array()
        .map(|value| value as f32)
}

#[cfg(test)]
mod tests {
    use crate::look_step;
    use ty_math::{TyQuaternionF64, TyVector3F64};

    /// The step of a head that `rotation` turns.
    fn step(rotation: TyQuaternionF64, across: f32, ahead: f32) -> TyVector3F64 {
        let rotation = rotation.to_array().map(|value| value as f32);

        TyVector3F64::from_array(look_step(rotation, across, ahead).map(f64::from))
    }

    #[test]
    fn a_level_head_walks_along_the_tracking_space() {
        let level = TyQuaternionF64::IDENTITY;

        assert_eq!(step(level, 0.0, 1.0), -TyVector3F64::Z);
        assert_eq!(step(level, 1.0, 0.0), TyVector3F64::X);
        assert_eq!(step(level, -0.5, -0.5), TyVector3F64::new(-0.5, 0.0, 0.5));
    }

    #[test]
    fn a_push_ahead_follows_the_line_of_sight() {
        // The head turns to its left, tips up, and rolls.
        let rotation = TyQuaternionF64::from_rotation_y(0.7)
            * TyQuaternionF64::from_rotation_x(0.5)
            * TyQuaternionF64::from_rotation_z(0.6);

        let sight = rotation * -TyVector3F64::Z;
        let ahead = step(rotation, 0.0, 1.0);

        assert!(sight.y > 0.4 && (ahead - sight).length() < 1e-6);

        // A push across stays level, square to the sight, and to the right.
        let across = step(rotation, 1.0, 0.0);

        assert!(across.y.abs() < 1e-6 && across.dot(sight).abs() < 1e-6);
        assert!((across.length() - 1.0).abs() < 1e-6);
        assert!(across.dot(rotation * TyVector3F64::X) > 0.0);
    }

    #[test]
    fn a_head_that_looks_straight_up_still_walks_to_its_side() {
        let up = TyQuaternionF64::from_rotation_x(std::f64::consts::FRAC_PI_2);
        let across = step(up, 1.0, 0.0);

        assert!((across - TyVector3F64::X).length() < 1e-6);
        assert!((step(up, 0.0, 1.0) - TyVector3F64::Y).length() < 1e-6);
    }
}
