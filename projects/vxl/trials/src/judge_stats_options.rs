/// What [`judge_stats`](crate::judge_stats()) compares.
#[derive(Clone, Debug, PartialEq)]
pub struct JudgeStatsOptions {
    /// The archived round to read in place of the live one.
    pub round: Option<String>,

    /// Arm A's sources, comma-separated, or `None` for every source arm B
    /// leaves.
    pub arm_a: Option<String>,

    /// Arm B's sources, comma-separated, or `None` for the `-2` slots.
    pub arm_b: Option<String>,
}
