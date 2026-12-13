use crate::{Dependencies, Result, VoxelInput, cli_value_parser, commands::ClipSelection};
use clap::Parser;
use voxcore::VoxMain;
use voxsmith::operations::animation::{AnimationShowLayout, animation_show};

/// Prints each clip's tracks: what each drives, how it moves between keys,
/// and each key's time and value.
#[derive(Clone, Debug, Parser)]
#[command(name = "show")]
pub struct AnimationShow {
    #[command(flatten)]
    input: VoxelInput,

    #[command(flatten)]
    selection: ClipSelection,

    /// How to lay out the clips.
    #[arg(
        value_name = "layout",
        long,
        default_value = "box-hierarchy",
        value_parser = cli_value_parser::<AnimationShowLayout>()
    )]
    layout: AnimationShowLayout,
}

impl AnimationShow {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let main: VoxMain = self.input.load(&dependencies)?;

        let clip_ids = self.selection.resolve(&main)?;

        let output = animation_show(&main, &clip_ids, self.layout);

        Ok(dependencies.write_stdout(output.as_bytes())?)
    }
}
