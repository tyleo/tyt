use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// A bench config failure.
#[derive(Debug)]
pub enum Error {
    /// A `.voxbenchconfig` failed to load.
    Load { error: String },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Load { error } => write!(f, "a `.voxbenchconfig` failed to load: {error}"),
        }
    }
}

impl StdError for Error {}
