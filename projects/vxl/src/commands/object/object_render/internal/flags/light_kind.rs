use crate::CliValue;

/// A light's kind, which decides the elements it takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LightKind {
    /// A rotation shining down its -Z from infinitely far away.
    Directional,

    /// A position with inverse-square falloff and an optional range.
    Point,

    /// A position shining down its -Z within a cone, falling off as a point
    /// light does.
    Spot,

    /// The ambient term, a sky color above and a ground color below.
    Hemisphere,
}

impl CliValue for LightKind {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            LightKind::Directional,
            "directional",
            "A rotation shining down its -Z from infinitely far away",
        ),
        (
            LightKind::Point,
            "point",
            "A position with inverse-square falloff and an optional range",
        ),
        (
            LightKind::Spot,
            "spot",
            "A position shining down its -Z within a cone, falling off as a point light does",
        ),
        (
            LightKind::Hemisphere,
            "hemisphere",
            "The ambient term, a sky color above and a ground color below",
        ),
    ];
}
