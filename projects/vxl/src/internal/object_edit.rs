use crate::{Dependencies, EditDocument, RequiredSelection, Result};
use branded_id::U32Id;
use clap::Args;
use voxconv::ext::VoxconvVoxMain;
use voxcore::BVoxObject;

/// The document an object-editing command rewrites and the objects it edits.
#[derive(Clone, Debug, Args)]
pub struct ObjectEdit {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    selection: RequiredSelection<BVoxObject>,
}

impl ObjectEdit {
    /// Runs `edit` over the document and the objects the selection matches
    /// there.
    pub fn edit<D: Dependencies>(
        self,
        dependencies: &D,
        edit: impl FnOnce(&mut VoxconvVoxMain, &[U32Id<BVoxObject>]) -> Result<()>,
    ) -> Result<()> {
        self.document.edit(dependencies, |main| {
            let object_ids = self.selection.resolve_objects(main)?;

            edit(main, &object_ids)
        })
    }
}
