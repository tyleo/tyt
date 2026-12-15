use crate::{VoxjFlipbookTrack, VoxjPaletteTrack, VoxjRigidTrack};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A named animation whose tracks share one timeline.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct VoxjClip {
    /// A label that other clips may share.
    pub name: String,

    /// Tracks that drive node transforms.
    #[cfg_attr(feature = "serde", serde(default))]
    pub rigid_tracks: Vec<VoxjRigidTrack>,

    /// Tracks that pick the frame a flipbook shows.
    #[cfg_attr(feature = "serde", serde(default))]
    pub flipbook_tracks: Vec<VoxjFlipbookTrack>,

    /// Tracks that drive material properties.
    #[cfg_attr(feature = "serde", serde(default))]
    pub palette_tracks: Vec<VoxjPaletteTrack>,
}
