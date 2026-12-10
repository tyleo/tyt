use crate::Error;
use std::fmt::Display;

/// A trial operation's failure, carrying `message`.
pub fn trial_error(message: impl Display) -> Error {
    Error::Trial(message.to_string())
}
