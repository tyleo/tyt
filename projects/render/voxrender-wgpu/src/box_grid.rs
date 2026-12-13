use std::collections::HashMap;
use ty_math::TyVector3F64;

/// A uniform grid of cubes over boxes. It finds the boxes whose bounds can
/// meet a box in work that scales with the boxes near it.
pub struct BoxGrid {
    /// The side of a cell.
    side: f64,

    /// The boxes whose bounds reach into each cell.
    cells: HashMap<[i64; 3], Vec<u32>>,
}

impl BoxGrid {
    /// A grid over boxes of `bounds`, each a low and a high corner. A cell's
    /// side is the median of the boxes' longest sides.
    pub fn new(bounds: &[(TyVector3F64, TyVector3F64)]) -> Self {
        let mut sides: Vec<f64> = (bounds.iter())
            .map(|(low, high)| (*high - *low).max_element())
            .collect();

        sides.sort_by(f64::total_cmp);

        let side = sides
            .get(sides.len() / 2)
            .copied()
            .unwrap_or(1.0)
            .max(1.0e-6);
        let mut grid = BoxGrid {
            side,
            cells: HashMap::new(),
        };

        for (index, (low, high)) in (0u32..).zip(bounds) {
            let cells: Vec<_> = grid.cells_of(*low, *high).collect();

            for cell in cells {
                grid.cells.entry(cell).or_default().push(index);
            }
        }

        grid
    }

    /// Writes into `found` the boxes whose cells meet those of the box from
    /// `low` to `high`. They come once each in the order the grid took them.
    pub fn near(&self, low: TyVector3F64, high: TyVector3F64, found: &mut Vec<u32>) {
        found.clear();

        for cell in self.cells_of(low, high) {
            if let Some(boxes) = self.cells.get(&cell) {
                found.extend(boxes);
            }
        }

        found.sort_unstable();
        found.dedup();
    }

    /// The cells the box from `low` to `high` reaches into.
    fn cells_of(&self, low: TyVector3F64, high: TyVector3F64) -> impl Iterator<Item = [i64; 3]> {
        let first = (low / self.side)
            .floor()
            .to_array()
            .map(|value| value as i64);
        let last = (high / self.side)
            .floor()
            .to_array()
            .map(|value| value as i64);

        let [x0, y0, z0] = first;
        let [x1, y1, z1] = last;

        (x0..=x1).flat_map(move |x| (y0..=y1).flat_map(move |y| (z0..=z1).map(move |z| [x, y, z])))
    }
}

#[cfg(test)]
mod tests {
    use crate::BoxGrid;
    use ty_math::TyVector3F64;

    #[test]
    fn a_grid_finds_each_box_that_meets_another_once() {
        // A spread of boxes of many sizes, some far past the grid's side.
        let mut seed = 7u64;

        let mut next = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);

            (seed >> 11) as f64 / (1u64 << 53) as f64
        };

        let mut random_box = || {
            let low = TyVector3F64::new(next(), next(), next()) * 20.0 - 10.0;
            let size =
                TyVector3F64::new(next(), next(), next()) * if next() < 0.1 { 12.0 } else { 1.5 };

            (low, low + size)
        };

        let boxes: Vec<_> = (0..400).map(|_| random_box()).collect();
        let grid = BoxGrid::new(&boxes);
        let mut found = Vec::new();

        for _ in 0..200 {
            let (low, high) = random_box();

            grid.near(low, high, &mut found);

            let meeting: Vec<u32> = (0u32..)
                .zip(&boxes)
                .filter(|(_, (a, b))| a.cmple(high).all() && b.cmpge(low).all())
                .map(|(index, _)| index)
                .collect();

            assert!(found.windows(2).all(|pair| pair[0] < pair[1]));
            assert!(meeting.iter().all(|index| found.contains(index)));
        }
    }
}
