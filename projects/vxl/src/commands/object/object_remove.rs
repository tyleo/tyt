use crate::{Dependencies, ObjectEdit, Result};
use clap::Parser;
use voxsmith::operations::object::remove_objects;

/// Removes objects, then each node the removal left childless.
#[derive(Clone, Debug, Parser)]
#[command(name = "remove")]
pub struct ObjectRemove {
    #[command(flatten)]
    objects: ObjectEdit,
}

impl ObjectRemove {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(remove_objects(main, object_ids)?)
        })
    }
}
