use serde::Deserialize;
use std::collections::BTreeMap;

/// One `judge/verdict-<n>.json` of a prompt.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct JudgeVerdict {
    /// Each label's rank, 1 for the best.
    pub ranks: BTreeMap<String, f64>,
}
