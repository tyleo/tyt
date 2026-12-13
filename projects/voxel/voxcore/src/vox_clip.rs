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

impl VoxClip {
    /// The latest key time across the clip's tracks, or `0` for a clip with
    /// no tracks.
    pub fn duration(&self) -> f64 {
        let rigid = self.rigid_tracks.iter().map(|track| &track.times);

        let flipbook = self.flipbook_tracks.iter().map(|track| &track.times);

        let palette = self.palette_tracks.iter().map(|track| &track.times);

        rigid
            .chain(flipbook)
            .chain(palette)
            .filter_map(|times| times.last().copied())
            .fold(0.0, f64::max)
    }
}
