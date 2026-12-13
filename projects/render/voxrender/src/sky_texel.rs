use crate::SkyFace;
use ty_math::TyVector3F64;

/// A pixel of a sky's cube.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SkyTexel {
    /// The face.
    pub face: SkyFace,

    /// The column, from the face's left edge.
    pub x: u32,

    /// The row, from the face's top edge.
    pub y: u32,
}

impl SkyTexel {
    /// The pixel `direction` looks through on a cube whose faces are
    /// `face_width` pixels wide.
    ///
    /// 1. The face is the axis of `direction`'s largest magnitude, toward
    ///    its sign. A tie goes to the first of X, Y, and Z
    /// 2. `direction` over its magnitude along the face's axis gives `a`
    ///    along the face's right and `b` along its up, each within `-1..=1`
    /// 3. The column is `floor((a + 1) / 2 * face_width)` and the row is
    ///    `floor((1 - b) / 2 * face_width)`. A face's far edges belong to
    ///    its last column and row
    ///
    /// A face's center lands on pixel `(face_width / 2, face_width / 2)`.
    ///
    /// Panics if `direction` is zero or not finite, or `face_width` is zero.
    pub fn from_direction(direction: TyVector3F64, face_width: u32) -> Self {
        assert!(
            direction.is_finite() && direction != TyVector3F64::ZERO,
            "a direction is finite and not zero"
        );
        assert!(face_width > 0, "a face is at least one pixel wide");

        let magnitude = direction.abs();

        let face = if magnitude.x >= magnitude.y && magnitude.x >= magnitude.z {
            if direction.x > 0.0 {
                SkyFace::PositiveX
            } else {
                SkyFace::NegativeX
            }
        } else if magnitude.y >= magnitude.z {
            if direction.y > 0.0 {
                SkyFace::PositiveY
            } else {
                SkyFace::NegativeY
            }
        } else if direction.z > 0.0 {
            SkyFace::PositiveZ
        } else {
            SkyFace::NegativeZ
        };

        // The face's axis holds the largest magnitude, so `a` and `b` lie
        // within -1..=1 exactly.
        let along = direction.dot(face.forward());
        let a = direction.dot(face.right()) / along;
        let b = direction.dot(face.up()) / along;

        let width = f64::from(face_width);
        let last = face_width - 1;

        SkyTexel {
            face,
            x: (((a + 1.0) / 2.0 * width).floor() as u32).min(last),
            y: (((1.0 - b) / 2.0 * width).floor() as u32).min(last),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{SkyFace, SkyTexel};
    use ty_math::TyVector3F64;

    fn texel(face: SkyFace, x: u32, y: u32) -> SkyTexel {
        SkyTexel { face, x, y }
    }

    #[test]
    fn each_axis_lands_on_its_face_at_the_pixel_past_the_center() {
        for face in SkyFace::ALL {
            assert_eq!(
                SkyTexel::from_direction(face.forward(), 8),
                texel(face, 4, 4)
            );
            assert_eq!(
                SkyTexel::from_direction(face.forward() * 3.0, 1),
                texel(face, 0, 0)
            );
        }
    }

    #[test]
    fn a_direction_picks_the_pixel_its_span_holds() {
        // Ahead, a little right and up: on the front face 8 wide, a = 0.3
        // gives column floor(5.2), and b = 0.6 gives row floor(1.6).
        let direction = TyVector3F64::new(0.3, 0.6, -1.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::NegativeZ, 5, 1)
        );

        // Behind, the columns run toward -X.
        let direction = TyVector3F64::new(0.3, 0.6, 1.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::PositiveZ, 2, 1)
        );

        // Overhead, the bottom rows lie toward -Z.
        let direction = TyVector3F64::new(0.3, 1.0, -0.6);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::PositiveY, 5, 6)
        );

        // Underfoot, the top rows lie toward -Z.
        let direction = TyVector3F64::new(0.3, -1.0, -0.6);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::NegativeY, 5, 1)
        );
    }

    #[test]
    fn a_pixel_holds_its_left_and_top_edges() {
        // a = 0.25 falls on the edge between columns 4 and 5 of 8.
        let direction = TyVector3F64::new(0.25, 0.0, -1.0);
        assert_eq!(SkyTexel::from_direction(direction, 8).x, 5);

        // b = 0.25 falls on the edge between rows 2 and 3 of 8.
        let direction = TyVector3F64::new(0.0, 0.25, -1.0);
        assert_eq!(SkyTexel::from_direction(direction, 8).y, 3);
    }

    #[test]
    fn edges_and_corners_go_to_the_first_axis_of_x_y_z() {
        // An edge between the front and the right goes to the right face, at
        // its left column.
        let direction = TyVector3F64::new(1.0, 0.0, -1.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::PositiveX, 0, 4)
        );

        // An edge between the front and the top goes to the top face. The
        // far edge belongs to its bottom row.
        let direction = TyVector3F64::new(0.0, 1.0, -1.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::PositiveY, 4, 7)
        );

        // An edge between the left and the top goes to the left face, at its
        // top row.
        let direction = TyVector3F64::new(-1.0, 1.0, 0.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::NegativeX, 4, 0)
        );

        // A corner of the front, the right, and the top goes to the right
        // face, at its top left.
        let direction = TyVector3F64::new(1.0, 1.0, -1.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::PositiveX, 0, 0)
        );

        // A corner of the back, the right, and the bottom goes to the right
        // face. Both far edges belong to its bottom right pixel.
        let direction = TyVector3F64::new(1.0, -1.0, 1.0);
        assert_eq!(
            SkyTexel::from_direction(direction, 8),
            texel(SkyFace::PositiveX, 7, 7)
        );
    }

    #[test]
    #[should_panic(expected = "a direction is finite and not zero")]
    fn a_zero_direction_panics() {
        SkyTexel::from_direction(TyVector3F64::ZERO, 8);
    }
}
