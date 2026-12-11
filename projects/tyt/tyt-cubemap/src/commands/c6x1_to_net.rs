use crate::{Dependencies, Result, c6x1_to_cube_net, identify_u32, square, with_temp_dir};
use clap::Parser;

/// Converts a c6x1 cube strip into a cube net cross layout.
#[derive(Clone, Debug, Parser)]
pub struct C6x1ToNet {
    /// Base name for the input strip (`<base>.png`).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-net`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Pads the output to a square canvas.
    #[arg(value_name = "square", long)]
    square: bool,

    /// Uses nearest-neighbor filtering on the final `--output-size` resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Final side length in pixels for each face in the output net. When set,
    /// the net is resized to this size. Combine with `--point` for
    /// nearest-neighbor filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl C6x1ToNet {
    /// Assembles the net in a temp directory and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-net", self.base));
        let out_path = format!("{out_base}.png");
        let strip_path = format!("{}.png", self.base);
        let size = identify_u32(&deps, &strip_path, "%h")?;

        with_temp_dir(&deps, |tmp_dir| {
            let net = c6x1_to_cube_net(
                &deps,
                &strip_path,
                size,
                tmp_dir,
                self.point,
                self.output_size,
            )?;
            if self.square {
                square(&deps, &net, &out_path)
            } else {
                deps.rename_file(&net, &out_path)
            }
        })?;

        deps.write_stdout(format!("Wrote: {out_path}\n").as_bytes())?;
        Ok(())
    }
}
