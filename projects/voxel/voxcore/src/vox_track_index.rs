use std::fmt::{Display, Formatter, Result as FmtResult};

/// A track's place in its [`VoxClip`](crate::VoxClip): the list and the index
/// within it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VoxTrackIndex {
    /// An index into `rigid_tracks`.
    Rigid(usize),

    /// An index into `flipbook_tracks`.
    Flipbook(usize),

    /// An index into `palette_tracks`.
    Palette(usize),
}

impl Display for VoxTrackIndex {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            VoxTrackIndex::Rigid(index) => write!(f, "rigid track {index}"),
            VoxTrackIndex::Flipbook(index) => write!(f, "flipbook track {index}"),
            VoxTrackIndex::Palette(index) => write!(f, "palette track {index}"),
        }
    }
}
