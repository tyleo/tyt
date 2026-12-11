use crate::{Dependencies, Result, VoxelInput, VoxjOutput};
use clap::Args;
use voxconv::ext::{VoxconvVoxMain, save_with_ext};
use voxsmith::Error as VoxsmithError;

/// The voxel document an edit command reads and the voxj document it writes.
#[derive(Clone, Debug, Args)]
pub struct EditDocument {
    #[command(flatten)]
    input: VoxelInput,

    #[command(flatten)]
    output: VoxjOutput,
}

impl EditDocument {
    /// Reads the input, runs `edit` over it, and writes the output. The loaded
    /// ext rides through boxed into the voxj `ext` block.
    pub fn edit<D: Dependencies>(
        self,
        dependencies: &D,
        edit: impl FnOnce(&mut VoxconvVoxMain) -> Result<()>,
    ) -> Result<()> {
        let (format, output) = self.output.resolve(&self.input.path);

        let mut main = self.input.load_with_ext(dependencies)?;

        edit(&mut main)?;

        // The writer writes each id as an array index, which needs the holes the
        // edit left compacted.
        main.gc().map_err(VoxsmithError::from)?;

        Ok(save_with_ext(dependencies, &format, main, &output)?)
    }
}
