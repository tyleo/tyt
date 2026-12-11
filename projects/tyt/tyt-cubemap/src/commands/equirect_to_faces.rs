use crate::{Dependencies, Result, crop_faces, equirect_to_cube, with_temp_dir};
use clap::Parser;

/// Converts an equirectangular panorama into six cube face images.
#[derive(Clone, Debug, Parser)]
pub struct EquirectToFaces {
    /// Base name for the input equirectangular image (`<base>.png`).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-cube`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Side length in pixels for each face.
    #[arg(value_name = "size", short, long, default_value_t = 512)]
    size: u32,

    /// Uses nearest-neighbor filtering on the final per-face `--output-size`
    /// resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Uses nearest-neighbor filtering (`interp=near`) on the `v360` reprojection
    /// itself.
    #[arg(value_name = "point-reprojection", long)]
    point_reprojection: bool,

    /// Final side length in pixels for each output face. When set, the faces
    /// are resized from `--size` to this size. Combine with `--point` for
    /// nearest-neighbor filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl EquirectToFaces {
    /// Reprojects the panorama and crops each face in a temp directory, then
    /// reports the written paths.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-cube", self.base));
        let equirect_path = format!("{}.png", self.base);

        with_temp_dir(&deps, |tmp_dir| {
            let c3x2_path = tmp_dir.join("c3x2.png").to_string_lossy().into_owned();
            equirect_to_cube(
                &deps,
                &equirect_path,
                3,
                self.size,
                self.point_reprojection,
                &c3x2_path,
            )?;
            crop_faces(
                &deps,
                &c3x2_path,
                3,
                self.size,
                &out_base,
                self.point,
                self.output_size,
            )
        })?;

        deps.write_stdout(format!("Wrote: {out_base}-*.png\n").as_bytes())?;
        Ok(())
    }
}
