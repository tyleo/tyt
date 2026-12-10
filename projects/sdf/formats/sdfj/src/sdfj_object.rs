#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A part's steps: an entry of
/// [`SdfjRuntimeState::objects`](crate::SdfjRuntimeState::objects).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjObject {
    /// The part's name.
    pub name: String,

    /// Indices into
    /// [`SdfjRuntimeState::steps`](crate::SdfjRuntimeState::steps), in list
    /// order.
    pub steps: Vec<usize>,
}
