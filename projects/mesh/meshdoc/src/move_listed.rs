use crate::{Error, Result};
use branded_id::{U32Id, soa::IdList};

/// Moves `id` to position `index` in `list`, shifting the entries between its
/// old and new positions one slot. Errors, changing nothing, with `unknown`
/// if `list` does not hold `id`, or if `index` is at or past its length.
pub fn move_listed<B, T>(
    list: &mut IdList<B, T>,
    id: U32Id<B>,
    index: usize,
    unknown: Error,
) -> Result<()> {
    if !list.is_retained(id) {
        return Err(unknown);
    }

    let count = list.len();

    if index >= count {
        return Err(Error::IndexPastCount { index, count });
    }

    list.move_to(id, index);

    Ok(())
}
