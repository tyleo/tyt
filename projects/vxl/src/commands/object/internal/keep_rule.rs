use crate::CliValue;
use voxsmith::operations::object::KeepRule;

impl CliValue for KeepRule {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (KeepRule::Any, "any", "Any cell of the block is live"),
        (
            KeepRule::Majority,
            "majority",
            "At least half of the block's cells are live",
        ),
        (KeepRule::All, "all", "Every cell of the block is live"),
    ];
}
