use crate::{Dependencies, DeserializePrefs};
use std::{
    io::{Error as IOError, Result as IOResult},
    path::Path,
};

/// Reads the `key` section from the config file at `path`. Returns `None` if
/// the file does not exist or the section is absent. An error starts with
/// `path`.
pub fn read_section<T>(
    dependencies: &impl Dependencies,
    codec: &impl DeserializePrefs<T>,
    path: &Path,
    key: &str,
) -> IOResult<Option<T>> {
    let at_path =
        |error: IOError| IOError::new(error.kind(), format!("{}: {error}", path.display()));

    let Some(bytes) = dependencies.read_file(path).map_err(at_path)? else {
        return Ok(None);
    };

    codec.deserialize_prefs(&bytes, key).map_err(at_path)
}
