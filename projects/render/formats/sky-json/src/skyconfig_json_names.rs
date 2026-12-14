#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The names a recipe's entries go by.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonNames {
    /// Indices into
    /// [`SkyconfigJsonRuntimeState::skies`](crate::SkyconfigJsonRuntimeState::skies),
    /// the names a bake reads skies by.
    pub skies: BTreeMap<String, usize>,

    /// Indices into
    /// [`SkyconfigJsonRuntimeState::sprites`](crate::SkyconfigJsonRuntimeState::sprites),
    /// the names a baked sky's sprites take.
    pub sprites: BTreeMap<String, usize>,
}
