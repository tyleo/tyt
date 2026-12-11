use crate::{Dependencies, Result, crop_faces, identify_u32};
use clap::Parser;

/// Extracts six cube face images from a c6x1 cube strip.
#[derive(Clone, Debug, Parser)]
pub struct C6x1ToFaces {
    /// Base name for the input strip (`<base>.png`).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-cube`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Uses nearest-neighbor filtering on the final `--output-size` resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Final side length in pixels for each output face. When set, the faces
    /// are resized to this size. Combine with `--point` for nearest-neighbor
    /// filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl C6x1ToFaces {
    /// Crops each face out of the strip with `ffmpeg` and reports the written
    /// paths.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-cube", self.base));
        let strip_path = format!("{}.png", self.base);
        let size = identify_u32(&deps, &strip_path, "%h")?;
        crop_faces(
            &deps,
            &strip_path,
            6,
            size,
            &out_base,
            self.point,
            self.output_size,
        )?;

        deps.write_stdout(format!("Wrote: {out_base}-*.png\n").as_bytes())?;
        Ok(())
    }
}
