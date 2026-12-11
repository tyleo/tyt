use crate::{Dependencies, ObjectSelection, Result, VoxelInput, commands::convert};
use clap::Parser;
use std::path::PathBuf;
use voxconv::WriteFormat;

/// Converts a voxel file to a format that takes no options.
#[derive(Clone, Debug, Parser)]
pub struct VoxDocToPlain {
    #[command(flatten)]
    input: VoxelInput,

    /// The output file to write. Defaults to the input path with the format's
    /// extension.
    #[arg(value_name = "output")]
    output: Option<PathBuf>,

    #[command(flatten)]
    selection: ObjectSelection,
}

impl VoxDocToPlain {
    /// Runs the command, writing `to`.
    pub fn execute(self, dependencies: impl Dependencies, to: WriteFormat) -> Result<()> {
        let output = self.input.output_path(self.output, to.extension());

        convert(
            &dependencies,
            &self.input,
            &output,
            &to,
            &self.selection,
            None,
        )
    }
}
