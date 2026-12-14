use crate::Error;
use std::result::Result as StdResult;

/// A result whose error is a sky generation [`Error`].
pub type Result<T> = StdResult<T, Error>;
