use crate::{Dependencies, ObjectEdit, ParentSelection, Result};
use clap::{ArgGroup, Parser};
use voxsmith::operations::object::unlink_objects;

/// Removes objects from one parent node, leaving an object with no parents
/// unplaced. Errors when the parent does not place one.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "unlink",
    group(
        ArgGroup::new("parent")
            .required(true)
            .multiple(true)
            .args(["select_parent", "select_parent_index"])
    )
)]
pub struct ObjectUnlink {
    #[command(flatten)]
    objects: ObjectEdit,

    #[command(flatten)]
    parent: ParentSelection,
}

impl ObjectUnlink {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            let parent_id = self.parent.resolve(main)?.expect("clap requires a parent");

            Ok(unlink_objects(main, object_ids, parent_id)?)
        })
    }
}
