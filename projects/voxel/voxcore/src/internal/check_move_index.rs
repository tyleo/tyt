use crate::{Error, Result};

/// Checks a move's target listing position `index` against the listing's
/// `count`. Errors if `index` is at or past `count`.
pub fn check_move_index(index: usize, count: usize) -> Result<()> {
    if index >= count {
        return Err(Error::IndexPastCount { index, count });
    }

    Ok(())
}
