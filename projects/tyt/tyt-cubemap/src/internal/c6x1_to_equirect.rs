use crate::{Dependencies, Result};

/// Reprojects the c6x1 strip `strip_path` into the equirectangular image
/// `out_path`. `point_reprojection` selects nearest-neighbor `v360`
/// interpolation.
pub fn c6x1_to_equirect(
    deps: &impl Dependencies,
    strip_path: &str,
    out_path: &str,
    point_reprojection: bool,
) -> Result<()> {
    let interp = if point_reprojection {
        ":interp=near"
    } else {
        ""
    };
    let vf = format!("v360=c6x1:e{interp}");
    deps.exec_ffmpeg([
        "-y",
        "-loglevel",
        "error",
        "-i",
        strip_path,
        "-vf",
        &vf,
        out_path,
    ])?;
    Ok(())
}
