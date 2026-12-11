use crate::{Dependencies, Result, resize};
use std::path::Path;

/// Face crops `(col, row, face_name)` in the c3x2 layout the cube net reads.
const C3X2_NET_FACES: &[(u32, u32, &str)] = &[
    (0, 0, "left"),
    (1, 0, "front"),
    (2, 0, "right"),
    (0, 1, "down"),
    (1, 1, "back"),
    (2, 1, "up"),
];

/// Assembles a cube-net cross layout from a c3x2 grid into
/// `{tmp_dir}/cube-net.png` and returns its path. `output_size` resizes the
/// result, with `point` selecting nearest-neighbor for that resize.
pub fn c3x2_to_cube_net(
    deps: &impl Dependencies,
    c3x2_path: &str,
    size: u32,
    tmp_dir: &Path,
    point: bool,
    output_size: Option<u32>,
) -> Result<String> {
    let tmp_png = |name: &str| {
        tmp_dir
            .join(format!("{name}.png"))
            .to_string_lossy()
            .into_owned()
    };

    // Extract individual faces from the c3x2 grid.
    for &(col, row, face) in C3X2_NET_FACES {
        let crop = format!("crop={size}:{size}:{}:{}", col * size, row * size);
        deps.exec_ffmpeg([
            "-y",
            "-i",
            c3x2_path,
            "-vf",
            &crop,
            "-frames:v",
            "1",
            &tmp_png(face),
        ])?;
    }

    // Assemble the cross layout from extracted faces.
    let cube_net_path = tmp_png("cube-net");
    let canvas = format!("{}x{}", 4 * size, 3 * size);
    deps.exec_magick([
        "-size",
        &canvas,
        "xc:transparent",
        "(",
        &tmp_png("right"),
        "-rotate",
        "270",
        ")",
        "-geometry",
        &format!("+{}+0", size),
        "-composite",
        &tmp_png("up"),
        "-geometry",
        &format!("+0+{}", size),
        "-composite",
        &tmp_png("front"),
        "-geometry",
        &format!("+{}+{}", size, size),
        "-composite",
        &tmp_png("back"),
        "-geometry",
        &format!("+{}+{}", 2 * size, size),
        "-composite",
        &tmp_png("left"),
        "-geometry",
        &format!("+{}+{}", 3 * size, size),
        "-composite",
        "(",
        &tmp_png("down"),
        "-rotate",
        "90",
        ")",
        "-geometry",
        &format!("+{}+{}", size, 2 * size),
        "-composite",
        &cube_net_path,
    ])?;

    if let Some(out_size) = output_size {
        let dimensions = format!("{}x{}", 4 * out_size, 3 * out_size);
        resize(deps, &cube_net_path, &dimensions, point)?;
    }

    Ok(cube_net_path)
}
