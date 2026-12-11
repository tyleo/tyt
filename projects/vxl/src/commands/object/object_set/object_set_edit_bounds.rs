use crate::{Dependencies, ObjectEdit, Result, vector3_i32};
use clap::{ArgAction, Parser};
use voxsmith::operations::object::set_edit_bounds;

/// Sets objects' build volumes to a node-local box without moving a voxel in
/// the scene.
#[derive(Clone, Debug, Parser)]
#[command(name = "edit-bounds")]
pub struct ObjectSetEditBounds {
    #[command(flatten)]
    objects: ObjectEdit,

    /// The box's min corner, as `node list --show-edit-bounds` prints it.
    #[arg(
        value_names = ["x", "y", "z"],
        long,
        num_args = 3,
        required = true,
        allow_negative_numbers = true,
        action = ArgAction::Set
    )]
    min: Vec<i32>,

    /// The box's max corner, as `node list --show-edit-bounds` prints it.
    #[arg(
        value_names = ["x", "y", "z"],
        long,
        num_args = 3,
        required = true,
        allow_negative_numbers = true,
        action = ArgAction::Set
    )]
    max: Vec<i32>,
}

impl ObjectSetEditBounds {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let min = vector3_i32(&self.min);

        let max = vector3_i32(&self.max);

        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(set_edit_bounds(main, object_ids, min, max)?)
        })
    }
}
