use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use tyt_common::ExecFailed;

/// An error from a material operation.
#[derive(Debug)]
pub enum Error {
    /// A texture lookup or input check failed.
    Glob(String),

    /// An I/O operation failed.
    IO(IOError),

    /// `magick` failed.
    Magick(ExecFailed),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Glob(msg) => write!(f, "{msg}"),
            Error::IO(e) => e.fmt(f),
            Error::Magick(failed) => write!(f, "magick {failed}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Glob(_) | Error::Magick(_) => None,
            Error::IO(e) => Some(e),
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}
