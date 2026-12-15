use crate::{bounds_around, box_corners};
use ty_math::{TyTransformF64, TyVector3F64, TyVector3U32};

/// The box in the world around the cells from `low` to before `high` of a
/// grid that `transform` places.
pub fn world_box(
    transform: &TyTransformF64,
    low: TyVector3U32,
    high: TyVector3U32,
) -> (TyVector3F64, TyVector3F64) {
    bounds_around(
        box_corners(low.as_dvec3(), high.as_dvec3())
            .map(|corner| transform.transform_point(corner)),
    )
}
