use ty_math::{TyBoundsF64, TyTransformF64, TyVector3F64, TyVector3U32};

/// The world bounds of the cells from `min` to `max` of a grid placed by
/// `transform`: the box around the eight transformed corners of the cells'
/// extent.
pub fn extent_bounds(
    transform: &TyTransformF64,
    min: TyVector3U32,
    max: TyVector3U32,
) -> TyBoundsF64 {
    let min = min.as_dvec3();
    let max = max.as_dvec3() + TyVector3F64::ONE;

    let corners = (0..8).map(|corner| {
        let pick = |axis: usize| {
            if corner & (1 << axis) == 0 {
                min[axis]
            } else {
                max[axis]
            }
        };

        transform.transform_point(TyVector3F64::new(pick(0), pick(1), pick(2)))
    });

    TyBoundsF64::from_points(corners).expect("eight corners bound a box")
}
