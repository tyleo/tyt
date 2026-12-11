use crate::{Dependencies, ObjectEdit, Result, cli_value_parser, commands::parse_resample_factor};
use clap::Parser;
use voxsmith::operations::object::{KeepRule, ResampleFactor, downsample_objects};

/// Merges objects' voxels into blocks of a factor per axis: a `10 x 10 x 10`
/// object becomes `5 x 5 x 5` at factor `2`. The blocks tile the node's
/// lattice, which grows the grid to cover an origin the factor does not
/// divide. `node set scale` keeps the object's size in the scene.
#[derive(Clone, Debug, Parser)]
#[command(name = "downsample")]
pub struct ObjectDownsample {
    #[command(flatten)]
    objects: ObjectEdit,

    /// How many voxels per axis merge into one, at least `2`.
    #[arg(value_name = "factor", long, value_parser = parse_resample_factor)]
    factor: ResampleFactor,

    /// When a block is kept live, by how many of its cells are. A kept block
    /// takes the material most of its live cells share.
    #[arg(
        value_name = "keep",
        long,
        default_value = "majority",
        value_parser = cli_value_parser::<KeepRule>()
    )]
    keep: KeepRule,
}

impl ObjectDownsample {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(downsample_objects(
                main,
                object_ids,
                self.factor,
                self.keep,
            )?)
        })
    }
}
