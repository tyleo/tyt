use crate::{CliValue, Error, PositiveF64, Result};
use clap::{ArgGroup, Args};
use std::num::NonZeroU32;
use voxsmith::utilities::{GridResolution, ResolutionReference};

/// The voxelize commands' voxel-size controls. Flattened onto each command,
/// which takes at most one of the two flags.
#[derive(Clone, Debug, Args)]
#[command(group(
    ArgGroup::new("grid_resolution").args(["resolution", "voxel_size"])
))]
pub struct GridResolutionOptions {
    /// Voxel count `n` along a reference side. The voxel size is that side divided by `n`. World references measure the whole model. Object references take the longest or shortest object. `reference` is one of:
    ///
    /// - `longest-world` or `shortest-world`
    /// - `world-x`, `world-y`, or `world-z`
    /// - `longest-object` or `shortest-object`
    /// - `longest-object-x`, `longest-object-y`, or `longest-object-z`
    /// - `shortest-object-x`, `shortest-object-y`, or `shortest-object-z`
    #[arg(value_names = ["reference", "n"], long, num_args = 2, verbatim_doc_comment)]
    resolution: Option<Vec<String>>,

    /// Edge length of one voxel in meters.
    #[arg(value_name = "voxel-size", long)]
    voxel_size: Option<PositiveF64>,
}

impl GridResolutionOptions {
    /// Resolves the voxel-size flags into a [`GridResolution`], `None` when
    /// neither is given. Rejects an unknown reference or a count below one.
    pub fn resolve(&self) -> Result<Option<GridResolution>> {
        if let Some(values) = &self.resolution {
            // A repeated `--resolution` appends past `num_args = 2`'s two values.
            let [reference, count] = values.as_slice() else {
                return Err(Error::usage("--resolution takes a reference and a count"));
            };

            let reference = ResolutionReference::parse(reference)
                .map_err(|message| Error::usage(format!("--resolution reference: {message}")))?;

            let Ok(count) = count.parse::<NonZeroU32>() else {
                return Err(Error::usage(format!(
                    "--resolution count `{count}` must be a whole number of at least 1"
                )));
            };

            return Ok(Some(GridResolution::ReferenceCount { reference, count }));
        }

        Ok(self
            .voxel_size
            .map(|size| GridResolution::VoxelSize(size.0)))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Result, commands::GridResolutionOptions, try_parse_args};
    use std::num::NonZeroU32;
    use voxsmith::utilities::{GridResolution, ResolutionReference};

    /// The resolution `args` resolve to.
    fn resolve(args: &[&str]) -> Result<Option<GridResolution>> {
        try_parse_args::<GridResolutionOptions>(args)
            .unwrap()
            .resolve()
    }

    #[test]
    fn each_flag_resolves_to_its_grid_resolution() {
        assert_eq!(
            resolve(&["--resolution", "world-y", "8"]).unwrap(),
            Some(GridResolution::ReferenceCount {
                reference: ResolutionReference::WorldY,
                count: NonZeroU32::new(8).unwrap(),
            })
        );
        assert_eq!(
            resolve(&["--voxel-size", "0.25"]).unwrap(),
            Some(GridResolution::VoxelSize(0.25))
        );
        assert_eq!(resolve(&[]).unwrap(), None);
    }

    #[test]
    fn a_zero_count_or_an_unknown_reference_errors() {
        assert!(resolve(&["--resolution", "longest-world", "0"]).is_err());
        assert!(resolve(&["--resolution", "long", "4"]).is_err());
    }

    #[test]
    fn the_two_flags_are_mutually_exclusive() {
        let both = [
            "--resolution",
            "longest-world",
            "32",
            "--voxel-size",
            "0.25",
        ];

        assert!(try_parse_args::<GridResolutionOptions>(&both).is_err());
    }
}
