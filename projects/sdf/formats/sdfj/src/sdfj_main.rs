use crate::SdfjRuntimeState;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The body of an SDF Json document.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjMain {
    /// The model's tables. Empty when the JSON omits them.
    pub runtime_state: SdfjRuntimeState,
}
