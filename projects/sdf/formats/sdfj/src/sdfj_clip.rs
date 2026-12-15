use crate::{SdfjFlipbookTrack, SdfjPaletteTrack, SdfjRigidTrack};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A named animation whose tracks share one timeline: an entry of
/// [`SdfjRuntimeState::animations`](crate::SdfjRuntimeState::animations).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjClip {
    /// A label that other clips may share.
    pub name: String,

    /// Tracks that move or turn parts. Empty when the JSON omits them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub rigid_tracks: Vec<SdfjRigidTrack>,

    /// Tracks that pick the frame a flipbook shows. Empty when the JSON omits
    /// them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub flipbook_tracks: Vec<SdfjFlipbookTrack>,

    /// Tracks that drive material properties. Empty when the JSON omits them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub palette_tracks: Vec<SdfjPaletteTrack>,
}
