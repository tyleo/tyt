use crate::{Dependencies, ObjectEdit, Result, commands::parse_resample_factor};
use clap::Parser;
use voxsmith::operations::object::{ResampleFactor, upsample_objects};

/// Splits each voxel of the objects into a block of a factor per axis: a
/// `10 x 10 x 10` object becomes `20 x 20 x 20` at factor `2`. The origin
/// scales with the grid. `node set scale` keeps the object's size in the
/// scene.
#[derive(Clone, Debug, Parser)]
#[command(name = "upsample")]
pub struct ObjectUpsample {
    #[command(flatten)]
    objects: ObjectEdit,

    /// How many voxels each voxel becomes per axis, at least `2`.
    #[arg(value_name = "factor", long, value_parser = parse_resample_factor)]
    factor: ResampleFactor,
}

impl ObjectUpsample {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(upsample_objects(main, object_ids, self.factor)?)
        })
    }
}
