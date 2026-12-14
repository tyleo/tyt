use crate::SkyconfigJsonRuntimeState;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The body of a Sky Config Json document.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyconfigJsonMain {
    /// The skies and the tables they draw from.
    pub runtime_state: SkyconfigJsonRuntimeState,
}
