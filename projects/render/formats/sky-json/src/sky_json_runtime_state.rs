use crate::SkyJsonSky;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a renderer reads of a baked sky document.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyJsonRuntimeState {
    /// The skies by the key a renderer picks one with.
    pub skies: BTreeMap<String, SkyJsonSky>,
}
