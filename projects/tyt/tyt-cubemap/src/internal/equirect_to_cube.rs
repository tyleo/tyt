use crate::{Dependencies, Result};

/// Reprojects the equirectangular image `equirect_path` into a cube layout of
/// `size` faces, `columns` to a row (`c6x1` or `c3x2`), at `out_path`.
/// `point_reprojection` selects nearest-neighbor `v360` interpolation.
pub fn equirect_to_cube(
    deps: &impl Dependencies,
    equirect_path: &str,
    columns: u32,
    size: u32,
    point_reprojection: bool,
    out_path: &str,
) -> Result<()> {
    let rows = 6 / columns;
    let interp = if point_reprojection {
        ":interp=near"
    } else {
        ""
    };
    let vf = format!(
        "v360=input=equirect:output=c{columns}x{rows}{interp},scale={}:{}",
        columns * size,
        rows * size,
    );
    deps.exec_ffmpeg(["-y", "-i", equirect_path, "-vf", &vf, out_path])?;
    Ok(())
}
