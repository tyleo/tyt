use crate::TileScene;

/// The lit words a baked file holds of each of `tiles`' placements, in the
/// placements' order: the first of the placement's words among the file's,
/// how many record cells its tiles hold, and how many glass cells. A
/// placement's words hold a word for each record cell, then one for each
/// glass cell. In a `tinted` scene each record cell's tint follows them.
pub fn lit_runs(tiles: &TileScene, tinted: bool) -> Vec<(u64, usize, usize)> {
    let mut first = 0;

    (tiles.placements.iter())
        .map(|placement| {
            let object = &tiles.objects[placement.object];
            let records: usize = (object.masks.tiles.iter())
                .map(|tile| tile.recorded.len())
                .sum();
            let glass: usize = (object.glass.tiles.iter())
                .map(|tile| tile.cells.len())
                .sum();
            let run = (first, records, glass);

            first += (records * if tinted { 2 } else { 1 } + glass) as u64;

            run
        })
        .collect()
}
