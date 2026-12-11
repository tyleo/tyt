use crate::{Dependencies, Result, c3x2_to_cube_net, equirect_to_cube, square, with_temp_dir};
use clap::Parser;

/// Converts an equirectangular panorama into a cube net cross layout.
#[derive(Clone, Debug, Parser)]
pub struct EquirectToNet {
    /// Base name for the input equirectangular image (`<base>.png`).
    #[arg(value_name = "base")]
    base: String,

    /// Output base name. Defaults to `<base>-cube-net`.
    #[arg(value_name = "output-base")]
    out_base: Option<String>,

    /// Side length in pixels for each face.
    #[arg(value_name = "size", short, long, default_value_t = 512)]
    size: u32,

    /// Pads the output to a square canvas.
    #[arg(value_name = "square", long)]
    square: bool,

    /// Uses nearest-neighbor filtering on the final `--output-size` resize.
    #[arg(value_name = "point", long, requires = "output_size")]
    point: bool,

    /// Uses nearest-neighbor filtering (`interp=near`) on the `v360` reprojection
    /// itself.
    #[arg(value_name = "point-reprojection", long)]
    point_reprojection: bool,

    /// Final side length in pixels for each face in the output net. When set,
    /// the net is resized from `--size` to this size. Combine with `--point`
    /// for nearest-neighbor filtering that preserves hard edges.
    #[arg(value_name = "output-size", long)]
    output_size: Option<u32>,
}

impl EquirectToNet {
    /// Assembles the net in a temp directory and reports the written path.
    pub fn execute(self, deps: impl Dependencies) -> Result<()> {
        let out_base = self
            .out_base
            .unwrap_or_else(|| format!("{}-cube-net", self.base));
        let out_path = format!("{out_base}.png");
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
            let net = c3x2_to_cube_net(
                &deps,
                &c3x2_path,
                self.size,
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
