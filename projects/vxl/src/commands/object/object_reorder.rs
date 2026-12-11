use crate::{Dependencies, EditDocument, RequiredSelection, Result};
use clap::Parser;
use voxcore::BVoxObject;
use voxsmith::Error as VoxsmithError;

/// Moves one object to a position in the object list.
#[derive(Clone, Debug, Parser)]
#[command(name = "reorder")]
pub struct ObjectReorder {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    selection: RequiredSelection<BVoxObject>,

    /// The position to move the object to, in the object list that
    /// `--select-index` counts.
    #[arg(value_name = "index", long)]
    index: usize,
}

impl ObjectReorder {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.document.edit(&dependencies, |main| {
            let object_id = self.selection.resolve_one_object(main)?;

            Ok(main
                .move_object(object_id, self.index)
                .map_err(VoxsmithError::from)?)
        })
    }
}
