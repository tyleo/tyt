use crate::CliValue;
use voxsmith::utilities::VectorComponent;

impl CliValue for VectorComponent {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (VectorComponent::R, "r", "Index 0, spelled `r`"),
        (VectorComponent::G, "g", "Index 1, spelled `g`"),
        (VectorComponent::B, "b", "Index 2, spelled `b`"),
        (VectorComponent::A, "a", "Index 3, spelled `a`"),
        (VectorComponent::X, "x", "Index 0, spelled `x`"),
        (VectorComponent::Y, "y", "Index 1, spelled `y`"),
        (VectorComponent::Z, "z", "Index 2, spelled `z`"),
        (VectorComponent::W, "w", "Index 3, spelled `w`"),
    ];
}
