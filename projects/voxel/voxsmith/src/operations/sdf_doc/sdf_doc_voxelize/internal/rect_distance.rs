use ty_math::TyVector2F64;

/// The signed distance to the point at `offset` from the rectangle with
/// `half_extents` around the origin.
pub fn rect_distance(offset: TyVector2F64, half_extents: TyVector2F64) -> f64 {
    let q = offset.abs() - half_extents;
    q.max(TyVector2F64::ZERO).length() + q.max_element().min(0.0)
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{assert_shape2d, rect_reference};
    use sdfcore::{SdfRectCorners, SdfShape2d};
    use ty_math::TyVector2F64;

    #[test]
    fn a_rect_rounds_inside_its_corners() {
        let min = TyVector2F64::new(-0.5, -0.25);
        let max = TyVector2F64::new(0.75, 0.5);
        let grid = (TyVector2F64::splat(-1.0), TyVector2F64::splat(1.0), 17);

        for round in [0.0, 0.2] {
            let shape = SdfShape2d::Rect {
                min,
                max,
                corners: SdfRectCorners::Round { radius: round },
            };

            assert_shape2d(vec![shape], grid, 1e-12, |point| {
                rect_reference(point, min + round, max - round) - round
            });
        }
    }
}
