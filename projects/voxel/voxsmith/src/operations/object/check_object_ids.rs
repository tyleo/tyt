use crate::{Error, Result};
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{BVoxObject, Error as VoxError, VoxExt, VoxMain};

/// Errors unless `object_ids` lists at least one object of `main`, each once.
/// `run` names what a run does with them, such as `renders`.
pub fn check_object_ids<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: impl IntoIterator<Item = U32Id<BVoxObject>>,
    run: &str,
) -> Result<()> {
    let mut seen = HashSet::new();

    for object_id in object_ids {
        if !seen.insert(object_id) {
            return Err(Error::invalid(format!(
                "object {object_id} is listed twice"
            )));
        }

        if main.object(object_id).is_none() {
            return Err(VoxError::UnknownObject { object_id }.into());
        }
    }

    if seen.is_empty() {
        return Err(Error::invalid(format!("a run {run} at least one object")));
    }

    Ok(())
}
