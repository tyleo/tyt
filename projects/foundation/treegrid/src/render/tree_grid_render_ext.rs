use crate::{BTreeGridNode, TreeGrid, TreeGridCells, render::Cell};
use branded_id::U32Id;

impl<C: TreeGridCells> TreeGrid<C> {
    /// `id`'s values rendered as cells, in order, under the node's format.
    pub(crate) fn value_cells(&self, id: U32Id<BTreeGridNode>) -> Vec<Cell> {
        let node = self.node(id);
        node.values
            .iter()
            .map(|value| Cell::render(self.cells(), node.format, value))
            .collect()
    }
}
