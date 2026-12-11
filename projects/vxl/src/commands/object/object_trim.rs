use crate::{Dependencies, ObjectEdit, Result};
use clap::Parser;
use voxsmith::operations::object::trim_objects;

/// Shrinks objects to their live voxels without moving a voxel in the scene.
#[derive(Clone, Debug, Parser)]
#[command(name = "trim")]
pub struct ObjectTrim {
    #[command(flatten)]
    objects: ObjectEdit,
}

impl ObjectTrim {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(trim_objects(main, object_ids)?)
        })
    }
}
