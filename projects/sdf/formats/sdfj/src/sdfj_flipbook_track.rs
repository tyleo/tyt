#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A track that picks the frame a flipbook shows. It always steps.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjFlipbookTrack {
    /// Index into
    /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes) of the
    /// flipbook it drives.
    pub node: usize,

    /// Key times in seconds.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
    pub times: Vec<f64>,

    /// Each key's frame, as an index into the flipbook's `frames`.
    pub frames: Vec<usize>,
}
