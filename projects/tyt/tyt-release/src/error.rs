use serde_json::Error as JsonError;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use toml_edit::TomlError;

/// An error from a release step.
#[derive(Debug)]
pub enum Error {
    /// An I/O operation failed.
    IO(IOError),

    /// JSON from cargo or the crates.io index failed to parse.
    Json(JsonError),

    /// A manifest failed to parse.
    Toml(TomlError),

    /// A release step could not proceed.
    Release(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::IO(e) => e.fmt(f),
            Error::Json(e) => e.fmt(f),
            Error::Toml(e) => e.fmt(f),
            Error::Release(message) => write!(f, "{message}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::IO(e) => Some(e),
            Error::Json(e) => Some(e),
            Error::Toml(e) => Some(e),
            Error::Release(_) => None,
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}

impl From<JsonError> for Error {
    fn from(e: JsonError) -> Self {
        Error::Json(e)
    }
}

impl From<TomlError> for Error {
    fn from(e: TomlError) -> Self {
        Error::Toml(e)
    }
}
