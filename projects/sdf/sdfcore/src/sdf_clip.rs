use crate::{SdfFlipbookTrack, SdfPaletteTrack, SdfRigidTrack};

/// An animation: tracks on one timeline. A clip holds at most one track per
/// target.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdfClip {
    /// A label that other clips may share.
    pub name: String,

    /// Tracks that move or turn parts.
    pub rigid_tracks: Vec<SdfRigidTrack>,

    /// Tracks that pick the frame a flipbook shows.
    pub flipbook_tracks: Vec<SdfFlipbookTrack>,

    /// Tracks that drive material properties.
    pub palette_tracks: Vec<SdfPaletteTrack>,
}
