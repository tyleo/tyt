use crate::{Dependencies, ObjectEdit, ParentSelection, Result};
use clap::Parser;
use voxsmith::operations::object::duplicate_objects;

/// Appends a copy of each object with the original's name and palettes. Every
/// parent of the original also places the copy, unless a parent selector gives
/// one node instead.
#[derive(Clone, Debug, Parser)]
#[command(name = "duplicate")]
pub struct ObjectDuplicate {
    #[command(flatten)]
    objects: ObjectEdit,

    #[command(flatten)]
    parent: ParentSelection,
}

impl ObjectDuplicate {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            let parent_id = self.parent.resolve(main)?;

            duplicate_objects(main, object_ids, parent_id)?;

            Ok(())
        })
    }
}
