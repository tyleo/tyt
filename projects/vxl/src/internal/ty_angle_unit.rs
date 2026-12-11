use crate::CliValue;
use ty_math::TyAngleUnit;

impl CliValue for TyAngleUnit {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (TyAngleUnit::Degrees, "deg", "Degrees"),
        (TyAngleUnit::Radians, "rad", "Radians"),
    ];
}
