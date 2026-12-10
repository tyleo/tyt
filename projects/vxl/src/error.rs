use clap::{Error as ClapError, error::ErrorKind};
use meshconv::Error as MeshconvError;
use sdfconv::Error as SdfconvError;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use voxconv::Error as VoxconvError;
use voxsmith::Error as VoxsmithError;
#[cfg(feature = "dev")]
use vxl_trials::Error as TrialsError;

/// An error from this crate.
#[derive(Debug)]
pub enum Error {
    /// An I/O failure.
    IO(IOError),

    /// A usage error, rendered and exited like a clap parse failure.
    Usage(ClapError),
}

impl Error {
    /// A usage error for a rule clap cannot express, presented like a clap parse
    /// failure: clap's formatting and exit code 2.
    pub(crate) fn usage(message: impl Display) -> Error {
        Error::Usage(ClapError::raw(
            ErrorKind::ValueValidation,
            format!("{message}\n"),
        ))
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::IO(e) => e.fmt(f),
            Error::Usage(e) => e.fmt(f),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::IO(e) => Some(e),
            Error::Usage(e) => Some(e),
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}

impl From<VoxconvError> for Error {
    fn from(e: VoxconvError) -> Self {
        Error::IO(IOError::other(e))
    }
}

impl From<MeshconvError> for Error {
    fn from(e: MeshconvError) -> Self {
        Error::IO(IOError::other(e))
    }
}

impl From<SdfconvError> for Error {
    fn from(e: SdfconvError) -> Self {
        Error::IO(IOError::other(e))
    }
}

impl From<VoxsmithError> for Error {
    fn from(e: VoxsmithError) -> Self {
        Error::IO(IOError::other(e))
    }
}

#[cfg(feature = "dev")]
impl From<TrialsError> for Error {
    fn from(e: TrialsError) -> Self {
        match e {
            TrialsError::IO(e) => Error::IO(e),

            e => Error::IO(IOError::other(e)),
        }
    }
}
