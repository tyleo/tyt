use sdfcore::SdfAxisRotation;
use ty_math::{TyQuaternionExt, TyQuaternionF64};

/// The unit quaternion of the axis rotations `rotation`, each applied after
/// the one before on the parent's axes.
pub fn rotation_quaternion(rotation: &[SdfAxisRotation]) -> TyQuaternionF64 {
    rotation
        .iter()
        .fold(TyQuaternionF64::IDENTITY, |quaternion, axis_rotation| {
            quaternion.rotate_around_axis(
                axis_rotation.axis.unit_vector3_f64(),
                axis_rotation.degrees.to_radians(),
            )
        })
}
