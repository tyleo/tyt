use crate::{Dependencies, NodeEdit, ParentSelection, Result};
use clap::Parser;
use voxsmith::operations::node::unlink_nodes;

/// Removes nodes from one parent node, or from the roots, leaving a node with no
/// parents unplaced. Errors when the edge does not exist.
#[derive(Clone, Debug, Parser)]
#[command(name = "unlink")]
pub struct NodeUnlink {
    #[command(flatten)]
    nodes: NodeEdit,

    #[command(flatten)]
    parent: ParentSelection,
}

impl NodeUnlink {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.nodes.edit(&dependencies, |main, node_ids| {
            let parent_id = self.parent.resolve(main)?;

            Ok(unlink_nodes(main, node_ids, parent_id)?)
        })
    }
}
