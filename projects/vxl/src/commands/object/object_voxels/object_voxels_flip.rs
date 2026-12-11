use crate::{Dependencies, ObjectEdit, Result, cli_value_parser};
use clap::Parser;
use ty_math::TyAxis3;
use voxsmith::operations::object::flip_object_voxels;

/// Mirrors objects' voxels in place along one grid axis.
#[derive(Clone, Debug, Parser)]
#[command(name = "flip")]
pub struct ObjectVoxelsFlip {
    #[command(flatten)]
    objects: ObjectEdit,

    /// The grid axis to mirror along.
    #[arg(value_name = "axis", long, value_parser = cli_value_parser::<TyAxis3>())]
    axis: TyAxis3,
}

impl ObjectVoxelsFlip {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(flip_object_voxels(main, object_ids, self.axis)?)
        })
    }
}
