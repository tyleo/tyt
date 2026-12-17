use branded_id::U32Id;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};
use voxcore::{BVoxClip, Error as VoxError};

/// An error from voxanim.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// A player asked for a clip that is not one of the document's.
    UnknownClip { clip_id: U32Id<BVoxClip> },

    /// A player cannot advance by `seconds`.
    Advance { seconds: f64 },

    /// voxcore refused to sample a clip.
    Vox { error: VoxError },

    /// A pose did not show, for `reason`.
    Show { reason: String },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::UnknownClip { clip_id } => {
                write!(f, "clip {} is not one of the document's", clip_id.to_u32())
            }

            Error::Advance { seconds } => write!(
                f,
                "a player cannot advance by {seconds} seconds, which is not a number of 0 or more"
            ),

            Error::Vox { error } => write!(f, "{error}"),

            Error::Show { reason } => write!(f, "the pose did not show: {reason}"),
        }
    }
}

impl StdError for Error {}

impl From<VoxError> for Error {
    fn from(error: VoxError) -> Self {
        Error::Vox { error }
    }
}
