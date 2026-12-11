/// Visits the six-connected in-grid neighbors of a raster cell index on a grid
/// of `nx` by `ny` by `nz` cells.
pub fn for_each_neighbor(
    cell: usize,
    nx: usize,
    ny: usize,
    nz: usize,
    mut visit: impl FnMut(usize),
) {
    let plane = ny * nz;

    let (x, rem) = (cell / plane, cell % plane);

    let (y, z) = (rem / nz, rem % nz);

    if x > 0 {
        visit(cell - plane);
    }

    if x + 1 < nx {
        visit(cell + plane);
    }

    if y > 0 {
        visit(cell - nz);
    }

    if y + 1 < ny {
        visit(cell + nz);
    }

    if z > 0 {
        visit(cell - 1);
    }

    if z + 1 < nz {
        visit(cell + 1);
    }
}
