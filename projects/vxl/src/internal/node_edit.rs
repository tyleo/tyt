use crate::{Dependencies, EditDocument, RequiredSelection, Result};
use branded_id::U32Id;
use clap::Args;
use voxconv::ext::VoxconvVoxMain;
use voxcore::BVoxHierarchyNode;

/// The document a node-editing command rewrites and the nodes it edits.
#[derive(Clone, Debug, Args)]
pub struct NodeEdit {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    selection: RequiredSelection<BVoxHierarchyNode>,
}

impl NodeEdit {
    /// Runs `edit` over the document and the nodes the selection matches
    /// there.
    pub fn edit<D: Dependencies>(
        self,
        dependencies: &D,
        edit: impl FnOnce(&mut VoxconvVoxMain, &[U32Id<BVoxHierarchyNode>]) -> Result<()>,
    ) -> Result<()> {
        self.document.edit(dependencies, |main| {
            let node_ids = self.selection.resolve_nodes(main)?;

            edit(main, &node_ids)
        })
    }
}
