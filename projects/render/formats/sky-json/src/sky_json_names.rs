#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The names other files find a document's entries by. One entry can have
/// several names.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonNames {
    /// Indices into
    /// [`SkyJsonRuntimeState::skies`](crate::SkyJsonRuntimeState::skies).
    pub skies: BTreeMap<String, usize>,

    /// Indices into
    /// [`SkyJsonRuntimeState::sprites`](crate::SkyJsonRuntimeState::sprites).
    pub sprites: BTreeMap<String, usize>,
}
