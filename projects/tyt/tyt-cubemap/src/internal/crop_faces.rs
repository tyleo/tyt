use crate::{C6X1_FACES, Dependencies, Result};

/// Crops the six `size` faces of `grid_path`, laid out `columns` to a row in
/// c6x1 face order, into `{out_base}-{face}.png`. `output_size` scales each
/// face, with `point` selecting nearest-neighbor for that scale.
pub fn crop_faces(
    deps: &impl Dependencies,
    grid_path: &str,
    columns: u32,
    size: u32,
    out_base: &str,
    point: bool,
    output_size: Option<u32>,
) -> Result<()> {
    let scale = match output_size {
        Some(out_size) if point => format!(",scale={out_size}:{out_size}:flags=neighbor"),
        Some(out_size) => format!(",scale={out_size}:{out_size}"),
        None => String::new(),
    };

    for (i, face) in (0..).zip(C6X1_FACES) {
        let (x, y) = (i % columns * size, i / columns * size);
        let vf = format!("crop={size}:{size}:{x}:{y}{scale}");
        let out_path = format!("{out_base}-{face}.png");
        deps.exec_ffmpeg([
            "-y",
            "-i",
            grid_path,
            "-vf",
            &vf,
            "-frames:v",
            "1",
            &out_path,
        ])?;
    }
    Ok(())
}
