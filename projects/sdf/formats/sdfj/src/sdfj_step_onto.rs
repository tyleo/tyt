#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The cells a `paint` or a `coat` keeps to: the `onto` of an
/// [`SdfjStep`](crate::SdfjStep).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SdfjStepOnto {
    /// Every live cell.
    // The braces make serde reject any key beside `kind`.
    All {},

    /// The cells the `add` steps at these indices into
    /// [`SdfjRuntimeState::steps`](crate::SdfjRuntimeState::steps) own.
    Steps { steps: Vec<usize> },
}
