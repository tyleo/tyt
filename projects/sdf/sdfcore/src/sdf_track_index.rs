use std::fmt::{Display, Formatter, Result as FmtResult};

/// A track's place in its [`SdfClip`](crate::SdfClip). The index displays as
/// `list[index]`, which points to the track in a clip.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SdfTrackIndex {
    /// An index into `rigidTracks`.
    Rigid(usize),

    /// An index into `flipbookTracks`.
    Flipbook(usize),

    /// An index into `paletteTracks`.
    Palette(usize),
}

impl Display for SdfTrackIndex {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            SdfTrackIndex::Rigid(index) => write!(f, "rigidTracks[{index}]"),
            SdfTrackIndex::Flipbook(index) => write!(f, "flipbookTracks[{index}]"),
            SdfTrackIndex::Palette(index) => write!(f, "paletteTracks[{index}]"),
        }
    }
}
