use crate::{Dependencies, Result, equirect_to_cube, resize};
use clap::Parser;

/// Converts an equirectangular panorama into a c6x1 cube strip.
#[derive(Clone, Debug, Parser)]
pub struct EquirectToC6x1 {
    /// Base name for the input equirectangular image (`<base>.png`).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-c6x1`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Side length in pixels for each face.
    #[arg(value_name = "size", short, long, default_value_t = 512)]
    size: u32,

    /// Uses nearest-neighbor filtering on the final `--output-size` resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Uses nearest-neighbor filtering (`interp=near`) on the `v360` reprojection
    /// itself.
    #[arg(value_name = "point-reprojection", long)]
    point_reprojection: bool,

    /// Final side length in pixels for each face in the output strip. When set,
    /// the strip is resized from `--size` to this size. Combine with `--point`
    /// for nearest-neighbor filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl EquirectToC6x1 {
    /// Reprojects the panorama with `ffmpeg` and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-c6x1", self.base));
        let out_path = format!("{out_base}.png");

        equirect_to_cube(
            &deps,
            &format!("{}.png", self.base),
            6,
            self.size,
            self.point_reprojection,
            &out_path,
        )?;

        if let Some(out_size) = self.output_size {
            resize(
                &deps,
                &out_path,
                &format!("{}x{out_size}", 6 * out_size),
                self.point,
            )?;
        }

        deps.write_stdout(format!("Wrote: {out_path}\n").as_bytes())?;
        Ok(())
    }
}
