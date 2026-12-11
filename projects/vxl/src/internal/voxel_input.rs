use crate::{
    Dependencies, Result, cli_value_parser, load_vox_main, resolve_read_format, warn_slashed_names,
};
use clap::Args;
use std::path::PathBuf;
use voxconv::{
    ReadFormat,
    ext::{VoxconvVoxMain, load_with_ext},
};
use voxcore::VoxMain;

/// The input voxel document and the format to read it as, shared by every
/// command that takes one.
#[derive(Clone, Debug, Args)]
pub struct VoxelInput {
    /// The input voxel file, in any supported format.
    #[arg(value_name = "input")]
    pub path: PathBuf,

    /// Source format of the input. Defaults to the format its extension
    /// implies.
    #[arg(value_name = "from", long, value_parser = cli_value_parser::<ReadFormat>())]
    from: Option<ReadFormat>,
}

impl VoxelInput {
    /// The format to read the input as: `--from` when given, else the format
    /// its extension implies. Errors when `--from` is absent and the
    /// extension implies no supported format.
    pub fn resolve_format(&self) -> Result<ReadFormat> {
        resolve_read_format(
            self.from,
            &self.path,
            ReadFormat::from_extension,
            "input",
            "--from",
        )
    }

    /// The input, read as it resolves into a bare state: [`load_vox_main()`].
    pub fn load<D: Dependencies>(&self, dependencies: &D) -> Result<VoxMain> {
        load_vox_main(dependencies, self.resolve_format()?, &self.path)
    }

    /// The input, read as it resolves into a state carrying the format's ext:
    /// [`load_with_ext()`] then [`warn_slashed_names()`].
    pub fn load_with_ext<D: Dependencies>(&self, dependencies: &D) -> Result<VoxconvVoxMain> {
        let main = load_with_ext(dependencies, self.resolve_format()?, &self.path)?;

        warn_slashed_names(dependencies, main.state())?;

        Ok(main)
    }

    /// `output` when given, else the input path with `extension`.
    pub fn output_path(&self, output: Option<PathBuf>, extension: &str) -> PathBuf {
        output.unwrap_or_else(|| self.path.with_extension(extension))
    }
}
