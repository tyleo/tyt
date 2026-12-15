use crate::{
    operations::sdf_doc::{Clarity, SdfGrid, is_exposed},
    utilities::FillMode,
};
use branded_id::{IdSlice, U32Id};
use sdfcore::BSdfMaterial;
use ty_math::TyVector3I32;

/// The live cells of `grid` that `fill_mode` keeps, each lattice index beside
/// its material, in a raster with x outermost.
pub fn fill_cells<'a>(
    grid: &'a SdfGrid,
    fill_mode: FillMode,
    clarities: &'a IdSlice<BSdfMaterial, Clarity>,
) -> impl Iterator<Item = (TyVector3I32, U32Id<BSdfMaterial>)> + 'a {
    grid.cells
        .iter()
        .enumerate()
        .filter_map(move |(index, cell)| {
            let material_id = cell.material?;
            let lattice_index = grid.lattice_index(index);

            let keeps = match fill_mode {
                FillMode::Solid => true,
                FillMode::Surface => is_exposed(grid, lattice_index, clarities),
            };

            keeps.then_some((lattice_index, material_id))
        })
}
