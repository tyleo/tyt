use crate::{Dependencies, Result, WriteFile, WriteFormat, write};
use sdfcore::SdfMain;
use std::path::Path;

/// Writes an [`SdfMain`] as the document at `output`: [`write()`], then the
/// file.
pub fn save<D: Dependencies + WriteFile>(
    dependencies: &D,
    format: &WriteFormat,
    main: &SdfMain,
    output: &Path,
) -> Result<()> {
    Ok(dependencies.write_file(output, &write(dependencies, format, main)?)?)
}
