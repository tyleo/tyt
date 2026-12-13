use crate::{VoxFlipbookTrack, VoxPaletteTrack, VoxRigidTrack};

/// An animation: tracks on one timeline. A clip holds at most one track per
/// target.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxClip {
    /// A label that other clips may share.
    pub name: String,

    /// Tracks that drive node transforms.
    pub rigid_tracks: Vec<VoxRigidTrack>,

    /// Tracks that pick the frame a flipbook shows.
    pub flipbook_tracks: Vec<VoxFlipbookTrack>,

    /// Tracks that drive material properties.
    pub palette_tracks: Vec<VoxPaletteTrack>,
}
