use std::f64::consts::{PI, TAU};
use ty_math::TyVector3F64;

/// A pixel of a sky's equirectangular image, which is twice as wide as it
/// is tall.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct EquirectTexel {
    /// The column, from the image's left edge.
    pub x: u32,

    /// The row, from the image's top edge.
    pub y: u32,
}

impl EquirectTexel {
    /// The pixel `direction` looks through on an image `width` pixels wide.
    ///
    /// 1. The azimuth is `atan2(x, -z)`: 0 toward -Z, growing toward +X. The
    ///    column is `floor((azimuth / (2 * pi) + 1 / 2) * width)`, which puts
    ///    -Z at the image's middle and +Z at its left and right edges
    /// 2. The elevation is `atan2(y, sqrt(x * x + z * z))`. The row is
    ///    `floor((1 / 2 - elevation / pi) * width / 2)`, from the zenith at
    ///    the top to the nadir at the bottom
    /// 3. The image's right and bottom edges belong to its last column and
    ///    row
    ///
    /// Panics if `direction` is zero or not finite, or `width` is under 2.
    pub fn from_direction(direction: TyVector3F64, width: u32) -> Self {
        assert!(
            direction.is_finite() && direction != TyVector3F64::ZERO,
            "a direction is finite and not zero"
        );
        assert!(width >= 2, "an equirectangular image is at least 2 wide");

        let azimuth = direction.x.atan2(-direction.z);
        let elevation = direction
            .y
            .atan2((direction.x * direction.x + direction.z * direction.z).sqrt());

        let height = width / 2;
        let column = (azimuth / TAU + 0.5) * f64::from(width);
        let row = (0.5 - elevation / PI) * f64::from(height);

        EquirectTexel {
            x: (column.floor() as u32).min(width - 1),
            y: (row.floor() as u32).min(height - 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::EquirectTexel;
    use ty_math::TyVector3F64;

    #[test]
    fn forward_lies_at_the_middle_and_the_poles_at_the_edges() {
        let texel =
            |x: f64, y: f64, z: f64| EquirectTexel::from_direction(TyVector3F64::new(x, y, z), 8);

        // Forward lands just past the middle, right a quarter further on.
        assert_eq!(texel(0.0, 0.0, -1.0), EquirectTexel { x: 4, y: 2 });
        assert_eq!(texel(1.0, 0.0, 0.0), EquirectTexel { x: 6, y: 2 });
        assert_eq!(texel(-1.0, 0.0, 0.0), EquirectTexel { x: 2, y: 2 });

        // Behind lands on the last column, and the poles land in the first and
        // last rows.
        assert_eq!(texel(0.0, 0.0, 1.0).x, 7);
        assert_eq!(texel(0.0, 1.0, -0.001).y, 0);
        assert_eq!(texel(0.0, -1.0, -0.001).y, 3);
    }
}
