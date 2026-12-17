use crate::PartF64;
use serde::{Deserialize, Serialize};

/// A profile's history scale, held still or handed to the Quest gallery's
/// budget.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum HistoryScaleEntry {
    /// Mirrors `--history-budget`.
    Budget {
        /// The part at the budget's best rung, at its start, and at its least
        /// rung.
        rungs: [PartF64; 3],
    },

    /// Mirrors `--history-scale`.
    Held {
        /// The part of the target's width and height each frame draws at.
        part: PartF64,
    },
}
