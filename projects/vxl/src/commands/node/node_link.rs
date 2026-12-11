use crate::{Dependencies, NodeEdit, ParentSelection, Result};
use clap::Parser;
use voxsmith::operations::node::link_nodes;

/// Places nodes under one more parent node, or in the roots. Errors when the
/// edge exists or would close a cycle.
#[derive(Clone, Debug, Parser)]
#[command(name = "link")]
pub struct NodeLink {
    #[command(flatten)]
    nodes: NodeEdit,

    #[command(flatten)]
    parent: ParentSelection,
}

impl NodeLink {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.nodes.edit(&dependencies, |main, node_ids| {
            let parent_id = self.parent.resolve(main)?;

            Ok(link_nodes(main, node_ids, parent_id)?)
        })
    }
}
