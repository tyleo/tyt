use crate::{SkyColor, SkyEntry};
use std::path::PathBuf;

/// The sky a renderer's flags choose: `--sky`, `--sky-file` with
/// `--sky-key`, `--sky-background`, or `None` for `--no-sky` or none of
/// them. Errors with the reason if a file comes without a key, a key
/// without a file, or two choices come together.
pub fn choose_sky(
    sky: Option<SkyEntry>,
    sky_file: Option<PathBuf>,
    sky_key: Option<String>,
    sky_background: Option<SkyColor>,
    no_sky: bool,
) -> Result<Option<SkyEntry>, String> {
    match (sky, sky_file, sky_key, sky_background, no_sky) {
        (None, None, None, None, _) => Ok(None),
        (Some(sky), None, None, None, false) => Ok(Some(sky)),
        (None, Some(path), Some(key), None, false) => Ok(Some(SkyEntry::File { path, key })),
        (None, None, None, Some(color), false) => Ok(Some(SkyEntry::color(color))),

        (None, Some(path), None, None, false) => Err(format!(
            "--sky-file `{}` needs --sky-key to pick one of its skies",
            path.display()
        )),

        (None, None, Some(key), None, false) => Err(format!(
            "--sky-key `{key}` needs --sky-file to name the file holding it"
        )),

        _ => Err(
            "--sky, --sky-file with --sky-key, --sky-background, and --no-sky each \
                  choose the sky alone"
                .to_owned(),
        ),
    }
}
