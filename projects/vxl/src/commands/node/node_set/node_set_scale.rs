use crate::{Dependencies, NodeEdit, Result, parse_finite_f64, vector3_f64};
use clap::{ArgAction, Parser};
use voxsmith::operations::node::set_node_scales;

/// Sets nodes' scales. A negative component mirrors that axis.
#[derive(Clone, Debug, Parser)]
#[command(name = "scale")]
pub struct NodeSetScale {
    #[command(flatten)]
    nodes: NodeEdit,

    /// The node's new scale. No component may be zero.
    #[arg(
        value_names = ["x", "y", "z"],
        long,
        num_args = 3,
        required = true,
        allow_negative_numbers = true,
        action = ArgAction::Set,
        value_parser = parse_finite_f64
    )]
    scale: Vec<f64>,
}

impl NodeSetScale {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let scale = vector3_f64(&self.scale);

        self.nodes.edit(&dependencies, |main, node_ids| {
            Ok(set_node_scales(main, node_ids, scale)?)
        })
    }
}
