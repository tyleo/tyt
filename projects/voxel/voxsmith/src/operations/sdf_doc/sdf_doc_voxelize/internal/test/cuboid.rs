use sdfcore::SdfShape3d;
use ty_math::TyVector3F64;

/// An unrounded box from `min` to `max`.
pub fn cuboid(min: [f64; 3], max: [f64; 3]) -> SdfShape3d {
    SdfShape3d::Box {
        min: TyVector3F64::from_array(min),
        max: TyVector3F64::from_array(max),
        round: 0.0,
    }
}
