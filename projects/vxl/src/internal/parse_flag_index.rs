use crate::{Error, Result};

/// Parses an index token of `flag`, a `u32` counted from `0`.
pub fn parse_flag_index(flag: &str, text: &str) -> Result<u32> {
    text.parse::<u32>().map_err(|_| {
        Error::usage(format!(
            "{flag} takes an index counted from 0, not `{text}`"
        ))
    })
}
