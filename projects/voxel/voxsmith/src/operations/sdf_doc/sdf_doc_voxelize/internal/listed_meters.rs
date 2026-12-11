use crate::operations::sdf_doc::meters;
use ty_math::TyVector3F64;

/// `value` as a list of meters, the way errors and reports show a point.
pub fn listed_meters(value: TyVector3F64) -> String {
    format!(
        "[{}, {}, {}]",
        meters(value.x),
        meters(value.y),
        meters(value.z)
    )
}
