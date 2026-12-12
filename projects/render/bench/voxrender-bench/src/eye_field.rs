use crate::ViewEye;
use ty_math::TyVector3F32;

/// The directions an eye sees in the world.
#[derive(Clone, Copy, Debug)]
pub struct EyeField {
    /// The unit direction the eye looks.
    pub forward: TyVector3F32,

    /// The unit normal of each side of the field, toward the field: the
    /// left, the right, the bottom, then the top.
    pub sides: [TyVector3F32; 4],

    /// The unit direction of each corner of the field, where two
    /// neighboring sides meet.
    pub corners: [TyVector3F32; 4],
}

impl EyeField {
    /// The field of `eye`.
    pub fn new(eye: &ViewEye) -> Self {
        let clip = eye.world_to_clip.to_cols_array();
        let row = |row: usize| [0, 4, 8].map(|column| clip[column + row] as f32).into();
        let [x, y, w]: [TyVector3F32; 3] = [row(0), row(1), row(3)];

        // A side holds the points where a clip coordinate meets w.
        let sides = [w + x, w - x, w + y, w - y].map(TyVector3F32::normalize);
        let forward = w.normalize();

        let corners = [(0, 2), (2, 1), (1, 3), (3, 0)].map(|(a, b)| {
            let corner = sides[a].cross(sides[b]).normalize();

            if corner.dot(forward) < 0.0 {
                -corner
            } else {
                corner
            }
        });

        EyeField {
            forward,
            sides,
            corners,
        }
    }

    /// The most degrees a corner of the field lies from where it lay in
    /// `last`.
    pub fn turned_from(&self, last: &EyeField) -> f32 {
        // The chord between two unit directions keeps a small angle exact.
        (self.corners.iter().zip(&last.corners))
            .map(|(corner, last)| {
                let chord = (*corner - *last).length() / 2.0;

                (2.0 * chord.min(1.0).asin()).to_degrees()
            })
            .fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use crate::{EyeField, ViewEye};
    use ty_math::{TyQuaternionF64, TyVector3F32, TyVector3F64};

    /// An eye at the origin that looks down -Z, turned `yaw` degrees about
    /// +Y, with a field 90 degrees wide and `tall` degrees tall.
    fn eye(yaw: f64, tall: f64) -> ViewEye {
        let rotation = TyQuaternionF64::from_rotation_y(yaw.to_radians());
        let up = (tall / 2.0).to_radians().tan();

        ViewEye::new(TyVector3F64::ZERO, rotation, -1.0, 1.0, up, -up)
    }

    fn near(a: TyVector3F32, b: [f32; 3]) -> bool {
        (a - TyVector3F32::from(b)).length() < 1e-5
    }

    #[test]
    fn a_field_holds_its_eyes_sides_and_corners() {
        let field = EyeField::new(&eye(0.0, 60.0));
        let half = 0.5f32.sqrt();
        let (up, along) = (0.5f32, 0.75f32.sqrt());

        assert!(near(field.forward, [0.0, 0.0, -1.0]));
        assert!(near(field.sides[0], [half, 0.0, -half]));
        assert!(near(field.sides[1], [-half, 0.0, -half]));
        assert!(near(field.sides[2], [0.0, along, -up]));
        assert!(near(field.sides[3], [0.0, -along, -up]));

        // The corner at the left and the bottom.
        let tangent = 30f32.to_radians().tan();
        let corner = TyVector3F32::new(-1.0, -tangent, -1.0).normalize();

        assert!(near(field.corners[0], corner.to_array()));
    }

    #[test]
    fn a_flat_field_turned_about_its_up_turns_its_corners_that_far() {
        let last = EyeField::new(&eye(0.0, 0.01));
        let turned = EyeField::new(&eye(10.0, 0.01)).turned_from(&last);

        assert!((turned - 10.0).abs() < 1e-3, "{turned}");
        assert_eq!(last.turned_from(&last), 0.0);
    }
}
