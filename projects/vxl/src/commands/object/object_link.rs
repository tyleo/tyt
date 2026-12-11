use crate::{Dependencies, ObjectEdit, ParentSelection, Result};
use clap::{ArgGroup, Parser};
use voxsmith::operations::object::link_objects;

/// Places objects under one more parent node. Errors when the parent already
/// places one.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "link",
    group(
        ArgGroup::new("parent")
            .required(true)
            .multiple(true)
            .args(["select_parent", "select_parent_index"])
    )
)]
pub struct ObjectLink {
    #[command(flatten)]
    objects: ObjectEdit,

    #[command(flatten)]
    parent: ParentSelection,
}

impl ObjectLink {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            let parent_id = self.parent.resolve(main)?.expect("clap requires a parent");

            Ok(link_objects(main, object_ids, parent_id)?)
        })
    }
}
