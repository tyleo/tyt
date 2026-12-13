use crate::EyeField;
use ty_math::TyVector3F32;

/// The directions a sort's boxes cover from where the head stood: each of
/// a pair's eyes' fields with its sides turned out by some degrees. The
/// default cover holds every direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SightCover {
    /// The unit normal of each side of each eye's cover, toward the cover.
    /// A cover without sides holds every direction.
    sides: Option<[[TyVector3F32; 4]; 2]>,

    /// The degrees the sides turned out by.
    turn: f32,
}

impl SightCover {
    /// The cover of `fields` with each side turned out by `turn` degrees.
    /// Where two opposite sides of a field would turn past a half turn
    /// between them, the cover holds every direction.
    pub fn new(fields: &[EyeField; 2], turn: f32) -> Self {
        let (sin, cos) = turn.to_radians().sin_cos();

        let bounded = fields.iter().all(|field| {
            let angle = |side: usize| {
                let sine = field.sides[side].dot(field.forward).clamp(-1.0, 1.0);

                sine.asin().to_degrees()
            };

            [(0, 1), (2, 3)]
                .iter()
                .all(|&(a, b)| angle(a) + angle(b) + 2.0 * turn < 180.0)
        });

        // A side turns out about the line where it meets the side across
        // the line of sight.
        let sides = bounded.then(|| {
            fields.map(|field| {
                field.sides.map(|side| {
                    let out = (field.forward - side * side.dot(field.forward)).normalize();

                    side * cos + out * sin
                })
            })
        });

        SightCover { sides, turn }
    }

    /// Whether a box within `bounds`, its low then its high corner, can
    /// show to an eye within `pad` of `from`, where the cover's head stood.
    pub fn sees(&self, from: [f32; 3], pad: f32, bounds: &[f32; 6]) -> bool {
        let Some(eyes) = &self.sides else {
            return true;
        };

        let low = TyVector3F32::from_slice(&bounds[..3]);
        let high = TyVector3F32::from_slice(&bounds[3..]);
        let center = (low + high) / 2.0 - TyVector3F32::from(from);
        let half = (high - low) / 2.0;

        eyes.iter()
            .any(|sides| (sides.iter()).all(|side| side.dot(center) + side.abs().dot(half) >= -pad))
    }

    /// How many degrees inside the cover the nearest corner of a field of
    /// `fields` lies, under 0 once a corner lies outside it.
    pub fn left(&self, fields: &[EyeField; 2]) -> f32 {
        let Some(eyes) = &self.sides else {
            return f32::INFINITY;
        };

        let least = (eyes.iter().zip(fields))
            .flat_map(|(sides, field)| {
                (sides.iter()).flat_map(|side| field.corners.map(|corner| side.dot(corner)))
            })
            .fold(f32::INFINITY, f32::min);

        least.clamp(-1.0, 1.0).asin().to_degrees()
    }

    /// Whether an order under the cover should have the next order under
    /// way.
    ///
    /// # Arguments
    ///
    /// 1. `turn`: how many degrees past the eyes' fields the cover of a sort
    ///    for a head at rest reaches
    /// 2. `swing`: how many degrees a corner of the eyes' fields moves
    ///    before an order asked for now can land. The cover is spent where
    ///    a corner lies within that of its sides. It is also spent where it
    ///    reaches over twice as far as `turn` and `swing` ask, as after a
    ///    head's turn slows
    pub fn spent(&self, fields: &[EyeField; 2], turn: f32, swing: f32) -> bool {
        self.left(fields) < swing || self.turn > 2.0 * (turn + swing)
    }
}

#[cfg(test)]
mod tests {
    use crate::{SightCover, row_fields as fields};

    /// A unit box whose middle lies at `x`, `y`, `z`.
    fn at(x: f32, y: f32, z: f32) -> [f32; 6] {
        [x - 0.5, y - 0.5, z - 0.5, x + 0.5, y + 0.5, z + 0.5]
    }

    #[test]
    fn a_cover_sees_the_boxes_within_its_turned_out_sides() {
        let cover = SightCover::new(&fields(0.0), 10.0);

        // 54 degrees left and 54 degrees right of the line of sight.
        let x = 54f32.to_radians().tan() * 100.0;

        assert!(cover.sees([0.0; 3], 0.0, &at(0.0, 0.0, -100.0)));
        assert!(cover.sees([0.0; 3], 0.0, &at(-x, 0.0, -100.0)));
        assert!(cover.sees([0.0; 3], 0.0, &at(x, 0.0, -100.0)));

        // 57 degrees, past the cover.
        let past = 57f32.to_radians().tan() * 100.0;

        assert!(!cover.sees([0.0; 3], 0.0, &at(past, 0.0, -100.0)));
        assert!(!cover.sees([0.0; 3], 0.0, &at(0.0, 0.0, 100.0)));
    }

    #[test]
    fn a_cover_sees_the_boxes_within_its_pad_of_where_the_head_stood() {
        let cover = SightCover::new(&fields(0.0), 0.0);

        assert!(cover.sees([0.0; 3], 2.0, &at(0.0, 0.0, 2.0)));
        assert!(!cover.sees([0.0; 3], 0.5, &at(0.0, 0.0, 2.0)));
    }

    #[test]
    fn a_cover_holds_eyes_that_turn_less_than_its_turn() {
        let cover = SightCover::new(&fields(0.0), 10.0);
        let left = [0.0, 4.0, 9.9].map(|yaw| cover.left(&fields(yaw)));

        assert!(
            left[0] > left[1] && left[1] > left[2] && left[2] > 0.0,
            "{left:?}"
        );
        assert!(cover.left(&fields(10.1)) < 0.0);
        assert!(cover.left(&fields(-10.1)) < 0.0);
    }

    #[test]
    fn a_cover_is_spent_once_the_eyes_swing_leaves_it() {
        let cover = SightCover::new(&fields(0.0), 10.0);

        assert!(!cover.spent(&fields(2.0), 10.0, 1.0));
        assert!(cover.spent(&fields(9.0), 10.0, 1.0));

        // A cover turned out over twice as far as the eyes need.
        assert!(cover.spent(&fields(0.0), 4.0, 0.0));
    }

    #[test]
    fn a_cover_whose_sides_turn_past_a_half_turn_holds_every_direction() {
        let cover = SightCover::new(&fields(0.0), 45.0);

        assert!(cover.sees([0.0; 3], 0.0, &at(0.0, 0.0, 100.0)));
        assert_eq!(cover.left(&fields(180.0)), f32::INFINITY);
        assert!(!cover.spent(&fields(180.0), 45.0, 0.0));
    }
}
