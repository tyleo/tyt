use crate::{Result, dependencies::Dependencies, run_checked, sheet_tile, trial_error};
use std::{ffi::OsString, path::Path};

/// Runs `magick` on view `index` of the review sheet at `sheet` with the
/// trailing `convert` arguments and returns what it writes to standard output.
pub fn crop_tile(
    dependencies: &impl Dependencies,
    sheet: &Path,
    index: usize,
    convert: &[OsString],
) -> Result<Vec<u8>> {
    let size = magick(
        dependencies,
        vec![
            "identify".into(),
            "-format".into(),
            "%w %h".into(),
            sheet.into(),
        ],
    )?;
    let size = String::from_utf8_lossy(&size);
    let mut parts = size.split_whitespace().map(str::parse::<i64>);
    let (Some(Ok(width)), Some(Ok(height))) = (parts.next(), parts.next()) else {
        return Err(trial_error(format!(
            "magick read no size of {}",
            sheet.display()
        )));
    };
    let (tile, x, y) = sheet_tile(width, height, index)
        .map_err(|e| trial_error(format!("{}: {e}", sheet.display())))?;

    let mut args: Vec<OsString> = vec![
        sheet.into(),
        "-crop".into(),
        format!("{tile}x{tile}+{x}+{y}").into(),
        "+repage".into(),
    ];
    args.extend(convert.iter().cloned());

    magick(dependencies, args)
}

/// Runs `magick` with `args`.
fn magick(dependencies: &impl Dependencies, args: Vec<OsString>) -> Result<Vec<u8>> {
    run_checked(dependencies, Path::new("magick"), &args)
}
