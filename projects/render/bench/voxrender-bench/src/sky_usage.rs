use crate::Error;
use std::io::{Error as IOError, ErrorKind};

/// The sky error that `message` gives.
pub fn sky_usage(message: String) -> Error {
    Error::Sky(IOError::new(ErrorKind::InvalidInput, message))
}
