use crate::{SkyColor, SkyEntry};
use std::path::PathBuf;

/// The sky a renderer's flags choose: `--sky`, `--sky-file` with
/// `--sky-key`, `--sky-background`, or `None` for none of them. Errors with
/// the reason if a file comes without a key, a key without a file, or two
/// choices come together.
pub fn choose_sky(
    sky: Option<SkyEntry>,
    sky_file: Option<PathBuf>,
    sky_key: Option<String>,
    sky_background: Option<SkyColor>,
) -> Result<Option<SkyEntry>, String> {
    match (sky, sky_file, sky_key, sky_background) {
        (None, None, None, None) => Ok(None),
        (Some(sky), None, None, None) => Ok(Some(sky)),
        (None, Some(path), Some(key), None) => Ok(Some(SkyEntry::File { path, key })),
        (None, None, None, Some(color)) => Ok(Some(SkyEntry::color(color))),

        (None, Some(path), None, None) => Err(format!(
            "--sky-file `{}` needs --sky-key to pick one of its skies",
            path.display()
        )),

        (None, None, Some(key), None) => Err(format!(
            "--sky-key `{key}` needs --sky-file to name the file holding it"
        )),

        _ => Err(
            "--sky, --sky-file with --sky-key, and --sky-background each choose the sky alone"
                .to_owned(),
        ),
    }
}
