use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};
use ty_preferences::ProfileError;

/// A bench config failure.
#[derive(Debug)]
pub enum Error {
    /// A `.voxbenchconfig` failed to load.
    Load { error: String },

    /// A profile failed to resolve.
    Profile(ProfileError),

    /// The profile `profile` sets both `keys`, whose options exclude each
    /// other.
    ExclusiveValues { profile: String, keys: [String; 2] },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Load { error } => write!(f, "a `.voxbenchconfig` failed to load: {error}"),

            Error::Profile(error) => error.fmt(f),

            Error::ExclusiveValues {
                profile,
                keys: [a, b],
            } => write!(
                f,
                "the profile `{profile}` sets `{a}` and `{b}`, whose options exclude each other"
            ),
        }
    }
}

impl StdError for Error {}
