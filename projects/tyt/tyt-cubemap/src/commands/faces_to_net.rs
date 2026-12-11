use crate::{
    Dependencies, Result, append_faces, c6x1_to_cube_net, identify_u32, square, with_temp_dir,
};
use clap::Parser;

/// Converts six cube face images into a cube net cross layout.
#[derive(Clone, Debug, Parser)]
pub struct FacesToNet {
    /// Base name for the input face files (`<base>-left.png`, etc.).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-cube-net`.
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

impl FacesToNet {
    /// Assembles the net in a temp directory and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-cube-net", self.base));
        let out_path = format!("{out_base}.png");
        let size = identify_u32(&deps, &format!("{}-front.png", self.base), "%w")?;

        with_temp_dir(&deps, |tmp_dir| {
            let strip_path = tmp_dir.join("strip.png").to_string_lossy().into_owned();
            append_faces(&deps, &self.base, &strip_path)?;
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
