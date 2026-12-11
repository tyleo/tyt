use crate::{Dependencies, EditDocument, RequiredSelection, Result};
use clap::Parser;
use voxcore::BVoxObject;
use voxsmith::Error as VoxsmithError;

/// Renames one object.
#[derive(Clone, Debug, Parser)]
#[command(name = "name")]
pub struct ObjectSetName {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    selection: RequiredSelection<BVoxObject>,

    /// The object's new name.
    #[arg(value_name = "name", long)]
    name: String,
}

impl ObjectSetName {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.document.edit(&dependencies, |main| {
            let object_id = self.selection.resolve_one_object(main)?;

            Ok(main
                .set_object_name(object_id, self.name)
                .map_err(VoxsmithError::from)?)
        })
    }
}
