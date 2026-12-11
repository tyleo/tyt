use crate::{Dependencies, ObjectEdit, Result, vector3_i32};
use clap::{ArgAction, Parser};
use voxsmith::operations::object::translate_object_voxels;

/// Moves objects' voxels within their grids. Errors when a voxel would leave
/// its grid.
#[derive(Clone, Debug, Parser)]
#[command(name = "translate")]
pub struct ObjectVoxelsTranslate {
    #[command(flatten)]
    objects: ObjectEdit,

    /// How far to move each voxel, in voxels.
    #[arg(
        value_names = ["dx", "dy", "dz"],
        long,
        num_args = 3,
        required = true,
        allow_negative_numbers = true,
        action = ArgAction::Set
    )]
    offset: Vec<i32>,
}

impl ObjectVoxelsTranslate {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let offset = vector3_i32(&self.offset);

        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(translate_object_voxels(main, object_ids, offset)?)
        })
    }
}
