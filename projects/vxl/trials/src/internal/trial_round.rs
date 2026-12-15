use crate::TrialArmRecord;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What `_runs/round.json` records of a round.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialRound {
    /// When the round was set up, in UTC.
    pub date: String,

    /// The harness's commit.
    pub commit: String,

    /// Whether the harness had changes past its commit.
    pub dirty: bool,

    /// The version of Claude Code the sessions run.
    pub claude_version: String,

    /// Each arm by its number, `1` or `2`.
    pub arms: BTreeMap<String, TrialArmRecord>,
}
