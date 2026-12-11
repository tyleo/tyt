use crate::CliValue;
use ty_math::TyAxis3;

impl CliValue for TyAxis3 {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (TyAxis3::X, "x", "The x-axis"),
        (TyAxis3::Y, "y", "The y-axis, up"),
        (TyAxis3::Z, "z", "The z-axis, toward the viewer"),
    ];
}
