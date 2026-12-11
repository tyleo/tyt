use crate::{Dependencies, EditDocument, ParentSelection, Result};
use clap::Parser;
use voxsmith::operations::node::add_node;

/// Adds an empty node with an identity transform under a parent node, or as
/// the last root.
#[derive(Clone, Debug, Parser)]
#[command(name = "add")]
pub struct NodeAdd {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    parent: ParentSelection,

    /// The new node's name.
    #[arg(value_name = "name", long)]
    name: String,
}

impl NodeAdd {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.document.edit(&dependencies, |main| {
            let parent_id = self.parent.resolve(main)?;

            add_node(main, self.name, parent_id)?;

            Ok(())
        })
    }
}
