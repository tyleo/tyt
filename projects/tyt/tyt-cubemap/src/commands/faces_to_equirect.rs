use crate::{
    Dependencies, Result, append_faces, c6x1_to_equirect, pixelate_faces, resize, with_temp_dir,
};
use clap::Parser;

/// Converts six cube face images into a single equirectangular panorama.
#[derive(Clone, Debug, Parser)]
pub struct FacesToEquirect {
    /// Base name for the input face files (`<base>-left.png`, etc.).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-equirect`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Uses nearest-neighbor filtering on the final `--output-size` resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Uses nearest-neighbor filtering (`interp=near`) on the `v360` reprojection
    /// itself.
    #[arg(value_name = "point-reprojection", long)]
    point_reprojection: bool,

    /// Pixelates (point-resizes) the faces to the given height in pixels before
    /// converting. Implies `--point-reprojection` so the downscaled pixel edges
    /// survive the reprojection.
    #[arg(value_name = "pixelate", long)]
    pixelate: Option<u32>,

    /// Final output height in pixels. When set, the equirectangular image is
    /// resized to this height. Combine with `--point` for nearest-neighbor
    /// filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl FacesToEquirect {
    /// Reprojects the faces in a temp directory and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-equirect", self.base));
        let point_reprojection = self.point_reprojection || self.pixelate.is_some();
        let out_path = format!("{out_base}.png");

        with_temp_dir(&deps, |tmp_dir| {
            let mut base = self.base.clone();
            if let Some(size) = self.pixelate {
                base = tmp_dir.join("face").to_string_lossy().into_owned();
                pixelate_faces(&deps, &self.base, &base, size, None)?;
            }
            let strip_path = tmp_dir.join("strip.png").to_string_lossy().into_owned();
            append_faces(&deps, &base, &strip_path)?;
            c6x1_to_equirect(&deps, &strip_path, &out_path, point_reprojection)?;
            if let Some(output_size) = self.output_size {
                resize(&deps, &out_path, &format!("x{output_size}"), self.point)?;
            }
            Ok(())
        })?;

        deps.write_stdout(format!("Wrote: {out_path}\n").as_bytes())?;
        Ok(())
    }
}
