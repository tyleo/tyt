use crate::{PositiveF64, commands::NonNegativeF64};
use serde::Deserialize;

/// A profile's bloom.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BloomEntry {
    /// Mirrors `--bloom-strength`.
    pub(crate) strength: NonNegativeF64,

    /// Mirrors `--bloom-radius`.
    pub(crate) radius: PositiveF64,

    /// Mirrors `--bloom-threshold`.
    pub(crate) threshold: NonNegativeF64,
}

impl Default for BloomEntry {
    /// The values a bloom takes for the keys it leaves out.
    fn default() -> Self {
        BloomEntry {
            strength: NonNegativeF64(1.0),
            radius: PositiveF64(0.03),
            threshold: NonNegativeF64(1.0),
        }
    }
}
