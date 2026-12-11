use crate::{Dependencies, NodeEdit, Result};
use clap::Parser;
use voxsmith::operations::node::remove_nodes;

/// Removes nodes, then each descendant node and object left with no parent.
#[derive(Clone, Debug, Parser)]
#[command(name = "remove")]
pub struct NodeRemove {
    #[command(flatten)]
    nodes: NodeEdit,
}

impl NodeRemove {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.nodes.edit(&dependencies, |main, node_ids| {
            Ok(remove_nodes(main, node_ids)?)
        })
    }
}
