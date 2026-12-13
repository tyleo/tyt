use crate::{Dependencies, Result, VoxelInput, cli_value_parser, commands::ClipSelection};
use clap::Parser;
use voxcore::VoxMain;
use voxsmith::operations::animation::{AnimationListLayout, animation_list};

/// Lists a document's clips, one row apiece, with each clip's duration and
/// track counts.
#[derive(Clone, Debug, Parser)]
#[command(name = "list")]
pub struct AnimationList {
    #[command(flatten)]
    input: VoxelInput,

    #[command(flatten)]
    selection: ClipSelection,

    /// How to lay out the listing.
    #[arg(
        value_name = "layout",
        long,
        default_value = "box-hierarchy",
        value_parser = cli_value_parser::<AnimationListLayout>()
    )]
    layout: AnimationListLayout,
}

impl AnimationList {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let main: VoxMain = self.input.load(&dependencies)?;

        let clip_ids = self.selection.resolve(&main)?;

        let output = animation_list(&main, &clip_ids, self.layout);

        Ok(dependencies.write_stdout(output.as_bytes())?)
    }
}
