use crate::{NamedCliValue, commands::UnitQuaternion};
use serde::Deserialize;
use ty_math::{TyAngleUnit, TyVector3F64};
use voxsmith::operations::object::Rotation;

/// A profile's rotation. Its `kind` picks the rotation flag it mirrors.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RotationEntry {
    /// Mirrors `--view-quaternion` and `--light-quaternion`.
    Quaternion { value: UnitQuaternion },

    /// Mirrors `--view-euler` and `--light-euler`. `unit` defaults to degrees.
    Euler {
        value: [f64; 3],

        #[serde(default = "degrees")]
        unit: NamedCliValue<TyAngleUnit>,
    },

    /// Mirrors `--view-look-at` and `--light-look-at`. `target` defaults to
    /// the frame's origin.
    LookAt {
        #[serde(default)]
        target: [f64; 3],
    },

    /// Mirrors `--view-angles` and `--light-angles`, in degrees.
    Angles { azimuth: f64, elevation: f64 },
}

impl RotationEntry {
    /// The rotation in voxsmith's shape.
    pub(crate) fn to_rotation(self) -> Rotation {
        match self {
            RotationEntry::Quaternion { value } => Rotation::Quaternion { value: value.0 },

            RotationEntry::Euler { value, unit } => Rotation::Euler {
                value: TyVector3F64::from_array(value),
                unit: unit.0,
            },

            RotationEntry::LookAt { target } => Rotation::LookAt {
                target: Some(TyVector3F64::from_array(target)),
            },

            RotationEntry::Angles { azimuth, elevation } => Rotation::Angles { azimuth, elevation },
        }
    }
}

/// The angle unit of an Euler rotation that sets none.
fn degrees() -> NamedCliValue<TyAngleUnit> {
    NamedCliValue(TyAngleUnit::Degrees)
}
