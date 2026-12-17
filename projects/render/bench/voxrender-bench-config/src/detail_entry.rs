use crate::NonNegativeF64;
use serde::{Deserialize, Serialize};

/// A profile's detail, held still or handed to the Quest gallery's budget.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum DetailEntry {
    /// Mirrors `--detail-budget`.
    Budget {
        /// The detail at the budget's best rung, at its start, and at its least
        /// rung.
        rungs: [NonNegativeF64; 3],
    },

    /// Mirrors `--detail`.
    Held {
        /// The fewest pixels a voxel spans before a coarser copy of its object
        /// draws in its place.
        pixels: NonNegativeF64,
    },
}
