use serde::Deserialize;
use ty_math::{TyQuaternionExt, TyQuaternionF64, UNIT_ROTATION_TOLERANCE};

/// A unit quaternion read from its `x`, `y`, `z`, and `w`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "[f64; 4]")]
pub struct UnitQuaternion(pub(crate) TyQuaternionF64);

impl TryFrom<[f64; 4]> for UnitQuaternion {
    type Error = String;

    /// Accepts the components of a quaternion of unit length.
    fn try_from([x, y, z, w]: [f64; 4]) -> Result<Self, Self::Error> {
        let quaternion = TyQuaternionF64::from_xyzw(x, y, z, w);

        if !quaternion.is_normalized_within(UNIT_ROTATION_TOLERANCE) {
            return Err(format!(
                "`{x} {y} {z} {w}` is not a unit quaternion; its length is {}",
                quaternion.length()
            ));
        }

        Ok(UnitQuaternion(quaternion))
    }
}

#[cfg(test)]
mod tests {
    use crate::commands::UnitQuaternion;

    #[test]
    fn a_unit_quaternion_reads_and_another_is_refused() {
        assert!(serde_json::from_str::<UnitQuaternion>("[0, 0, 0, 1]").is_ok());
        assert!(serde_json::from_str::<UnitQuaternion>("[1, 1, 0, 0]").is_err());
    }
}
