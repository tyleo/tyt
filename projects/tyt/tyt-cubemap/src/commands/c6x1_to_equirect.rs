use crate::{Dependencies, Result, c6x1_to_equirect, resize};
use clap::Parser;

/// Converts a c6x1 cube strip into an equirectangular panorama.
#[derive(Clone, Debug, Parser)]
pub struct C6x1ToEquirect {
    /// Base name for the input strip (`<base>.png`).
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

    /// Final output height in pixels. When set, the equirectangular image is
    /// resized to this height. Combine with `--point` for nearest-neighbor
    /// filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl C6x1ToEquirect {
    /// Reprojects the strip with `ffmpeg` and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-equirect", self.base));
        let out_path = format!("{out_base}.png");

        let strip_path = format!("{}.png", self.base);
        c6x1_to_equirect(&deps, &strip_path, &out_path, self.point_reprojection)?;
        if let Some(output_size) = self.output_size {
            resize(&deps, &out_path, &format!("x{output_size}"), self.point)?;
        }

        deps.write_stdout(format!("Wrote: {out_path}\n").as_bytes())?;
        Ok(())
    }
}
