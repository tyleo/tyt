use sdfcore::SdfSide;

/// The `sides` of a `coat` that reads every side.
pub fn all_sides() -> Vec<SdfSide> {
    vec![
        SdfSide::NegativeX,
        SdfSide::NegativeY,
        SdfSide::NegativeZ,
        SdfSide::PositiveX,
        SdfSide::PositiveY,
        SdfSide::PositiveZ,
    ]
}
