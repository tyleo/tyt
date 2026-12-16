use ty_math::{TyLinSrgbF64, TyVector3F64};

/// glTF's floor under the gap between a spot's cone cosines, as the
/// reference keeps it.
const MIN_CONE_WIDTH: f64 = 1e-3;

/// A point or spot light as a view shades it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewLamp {
    /// The position in the world, in meters.
    pub position: TyVector3F64,

    /// The color times the strength.
    pub light: TyLinSrgbF64,

    /// The meters the light reaches, or `None` where it reaches everywhere.
    pub range: Option<f64>,

    /// A spot light's cone: the unit direction it shines along, then its
    /// inner and outer half-angles in radians.
    pub cone: Option<(TyVector3F64, f64, f64)>,

    /// Whether the light casts its shadow per corner, else none.
    pub shadow: bool,

    /// Whether the view bakes the light's diffuse part at each face corner
    /// as it builds, else each fragment shades under the light.
    pub baked: bool,
}

impl ViewLamp {
    /// The scale and offset that take the cosine between the cone's axis and
    /// a direction from the light to glTF's ramp before its clamp and
    /// square. A point light's give 1 in every direction.
    pub fn cone_terms(&self) -> (f64, f64) {
        let Some((_, inner, outer)) = self.cone else {
            return (0.0, 1.0);
        };

        let scale = 1.0 / (inner.cos() - outer.cos()).max(MIN_CONE_WIDTH);

        (scale, -outer.cos() * scale)
    }

    /// Whether the light can reach some of the box from `low` to `high` in
    /// the world: the box comes nearer than the range and meets the cone.
    pub fn reaches(&self, low: TyVector3F64, high: TyVector3F64) -> bool {
        let nearest = self.position.clamp(low, high);

        if (self.range).is_some_and(|range| (nearest - self.position).length() >= range) {
            return false;
        }

        let Some((axis, _, outer)) = self.cone else {
            return true;
        };

        // The cone, widened by the angle the sphere around the box spans.
        let center = (low + high) * 0.5;
        let radius = (high - low).length() * 0.5;
        let offset = center - self.position;
        let distance = offset.length();

        if distance <= radius {
            return true;
        }

        let angle = (axis.dot(offset) / distance).clamp(-1.0, 1.0).acos();

        angle <= outer + (radius / distance).asin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A white lamp at `position` reaching `range` meters, a spot with
    /// `cone` where one is given.
    fn lamp(
        position: [f64; 3],
        range: Option<f64>,
        cone: Option<(TyVector3F64, f64, f64)>,
    ) -> ViewLamp {
        ViewLamp {
            position: TyVector3F64::from_array(position),
            light: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            range,
            cone,
            shadow: true,
            baked: false,
        }
    }

    #[test]
    fn a_lamp_reaches_the_boxes_nearer_than_its_range() {
        let low = TyVector3F64::new(2.0, 0.0, 0.0);
        let high = TyVector3F64::new(3.0, 1.0, 1.0);

        assert!(lamp([0.0, 0.5, 0.5], Some(2.5), None).reaches(low, high));
        assert!(!lamp([0.0, 0.5, 0.5], Some(2.0), None).reaches(low, high));
        assert!(lamp([0.0, 0.5, 0.5], None, None).reaches(low, high));
    }

    #[test]
    fn a_spot_reaches_the_boxes_its_cone_meets() {
        let down = Some((-TyVector3F64::Y, 0.2, 0.4));
        let spot = lamp([0.0, 10.0, 0.0], None, down);

        let under = (TyVector3F64::new(-1.0, 0.0, -1.0), TyVector3F64::ONE);
        let edge = (
            TyVector3F64::new(4.0, 0.0, 0.0),
            TyVector3F64::new(5.0, 1.0, 1.0),
        );
        let aside = (
            TyVector3F64::new(9.0, 0.0, 0.0),
            TyVector3F64::new(10.0, 1.0, 1.0),
        );

        assert!(spot.reaches(under.0, under.1));
        assert!(spot.reaches(edge.0, edge.1));
        assert!(!spot.reaches(aside.0, aside.1));
    }

    #[test]
    fn a_point_light_takes_the_whole_ramp() {
        let point = lamp([0.0; 3], None, None);
        let spot = lamp([0.0; 3], None, Some((TyVector3F64::Z, 0.0, 0.5)));
        let (scale, offset) = spot.cone_terms();

        assert_eq!(point.cone_terms(), (0.0, 1.0));
        assert!((0.5f64.cos() * scale + offset).abs() < 1e-12);
        assert!((scale + offset - 1.0).abs() < 1e-12);
    }
}
