use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use tyt_common::ExecFailed;

/// An error from a cubemap operation.
#[derive(Debug)]
pub enum Error {
    /// `ffmpeg` failed.
    Ffmpeg(ExecFailed),

    /// An I/O operation failed.
    IO(IOError),

    /// `magick` failed.
    Magick(ExecFailed),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Ffmpeg(failed) => write!(f, "ffmpeg {failed}"),
            Error::IO(e) => e.fmt(f),
            Error::Magick(failed) => write!(f, "magick {failed}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Ffmpeg(_) | Error::Magick(_) => None,
            Error::IO(e) => Some(e),
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}
