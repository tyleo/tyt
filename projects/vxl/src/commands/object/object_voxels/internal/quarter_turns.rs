use crate::CliValue;
use voxsmith::operations::object::QuarterTurns;

impl CliValue for QuarterTurns {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (QuarterTurns::One, "1", "A quarter turn"),
        (QuarterTurns::Two, "2", "A half turn"),
        (QuarterTurns::Three, "3", "Three quarter turns"),
    ];
}
