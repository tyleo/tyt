use crate::{Dependencies, Result, append_faces, resize};
use clap::Parser;

/// Combines six cube face images into a c6x1 cube strip.
#[derive(Clone, Debug, Parser)]
pub struct FacesToC6x1 {
    /// Base name for the input face files (`<base>-left.png`, etc.).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-c6x1`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Uses nearest-neighbor filtering on the final `--output-size` resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Final side length in pixels for each face in the output strip. When set,
    /// the strip is resized to this size. Combine with `--point` for
    /// nearest-neighbor filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl FacesToC6x1 {
    /// Appends the faces with `magick` and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-c6x1", self.base));
        let out_path = format!("{out_base}.png");

        append_faces(&deps, &self.base, &out_path)?;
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
