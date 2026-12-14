use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// An error validating a Sky Json document.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The document breaks a format rule. The message says which entry and
    /// how.
    Invalid(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Invalid(message) => write!(f, "{message}"),
        }
    }
}

impl StdError for Error {}
