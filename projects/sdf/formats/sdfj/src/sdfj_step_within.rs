#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The bound of a `coat`: the `within` of an [`SdfjStep`](crate::SdfjStep).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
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
pub enum SdfjStepWithin {
    /// No bound.
    // The braces make serde reject any key beside `kind`.
    Anywhere {},

    /// The cells of the shape at this index into
    /// [`SdfjRuntimeState::shapes3d`](crate::SdfjRuntimeState::shapes3d).
    Shape { shape: usize },
}
