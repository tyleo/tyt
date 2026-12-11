use crate::{Dependencies, Result};

/// Resizes the image at `path` in place to the `magick` geometry `dimensions`,
/// with `point` selecting nearest-neighbor filtering.
pub fn resize(deps: &impl Dependencies, path: &str, dimensions: &str, point: bool) -> Result<()> {
    let mut args = vec![path];
    if point {
        args.extend(["-filter", "point"]);
    }
    args.extend(["-resize", dimensions, path]);
    deps.exec_magick(args)?;
    Ok(())
}
