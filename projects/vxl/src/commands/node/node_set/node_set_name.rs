use crate::{Dependencies, EditDocument, RequiredSelection, Result};
use clap::Parser;
use voxcore::BVoxHierarchyNode;
use voxsmith::Error as VoxsmithError;

/// Renames one node.
#[derive(Clone, Debug, Parser)]
#[command(name = "name")]
pub struct NodeSetName {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    selection: RequiredSelection<BVoxHierarchyNode>,

    /// The node's new name.
    #[arg(value_name = "name", long)]
    name: String,
}

impl NodeSetName {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.document.edit(&dependencies, |main| {
            let node_id = self.selection.resolve_one_node(main)?;

            Ok(main
                .set_hierarchy_node_name(node_id, self.name)
                .map_err(VoxsmithError::from)?)
        })
    }
}
