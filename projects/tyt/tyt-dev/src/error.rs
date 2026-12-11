use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use tyt_release::Error as ReleaseError;

/// An error from a development command.
#[derive(Debug)]
pub enum Error {
    /// An I/O operation failed.
    IO(IOError),

    /// A step could not proceed.
    Dev(String),

    /// A release step failed.
    Release(ReleaseError),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::IO(e) => e.fmt(f),
            Error::Dev(msg) => write!(f, "{msg}"),
            Error::Release(e) => e.fmt(f),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::IO(e) => Some(e),
            Error::Dev(_) => None,
            Error::Release(e) => Some(e),
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}

impl From<ReleaseError> for Error {
    fn from(e: ReleaseError) -> Self {
        Error::Release(e)
    }
}
