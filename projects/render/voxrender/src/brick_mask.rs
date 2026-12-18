use std::array;
use ty_math::TyVector3U32;

/// The log2 of the side in cells of the finest bricks.
const FINE_BITS: u32 = 2;

/// The log2 of the side in cells of each coarser level's bricks, finest
/// first.
const LEVEL_BITS: [u32; 2] = [4, 6];

/// Which cells of a grid are live, and which bricks of 4, 16 and 64 cells on
/// a side hold a live cell. A brick starts at multiples of its side on each
/// axis.
#[derive(Clone, Debug, PartialEq)]
pub struct BrickMask {
    /// The finest bricks along each axis.
    counts: [u32; 3],

    /// A word per finest brick in raster order with x outermost, with a bit
    /// per cell set where the cell is live.
    cells: Vec<u64>,

    /// One level per coarser brick side, finest first.
    levels: [Level; 2],
}

impl BrickMask {
    /// The mask of a grid of `bounds` with no live cell.
    pub fn new(bounds: TyVector3U32) -> Self {
        let counts = bounds.to_array().map(|side| side.div_ceil(1 << FINE_BITS));
        let bricks = counts
            .iter()
            .map(|&count| count as usize)
            .product::<usize>();

        BrickMask {
            counts,
            cells: vec![0; bricks],
            levels: LEVEL_BITS.map(|bits| Level::new(bounds, bits)),
        }
    }

    /// The side of the largest brick holding the cell at `position` with no
    /// live cell, or `None` when the finest brick holding it has one.
    #[inline]
    pub fn empty_side(&self, position: TyVector3U32) -> Option<u32> {
        if self.cells[self.brick(position)] != 0 {
            return None;
        }

        let mut side = 1 << FINE_BITS;

        for level in &self.levels {
            if !level.is_empty(position) {
                break;
            }

            side = 1 << level.bits;
        }

        Some(side)
    }

    /// Whether the cell at `position` is live.
    #[inline]
    pub fn is_live(&self, position: TyVector3U32) -> bool {
        self.cells[self.brick(position)] & cell_bit(position) != 0
    }

    /// Marks the cell at `position` live.
    pub fn set_live(&mut self, position: TyVector3U32) {
        let brick = self.brick(position);

        self.cells[brick] |= cell_bit(position);

        for level in &mut self.levels {
            level.set(position, true);
        }
    }

    /// Marks the cell at `position` of a grid of `bounds` empty, then clears
    /// each brick holding it that holds no live cell.
    pub fn clear(&mut self, bounds: TyVector3U32, position: TyVector3U32) {
        let brick = self.brick(position);

        self.cells[brick] &= !cell_bit(position);

        if self.cells[brick] != 0 {
            return;
        }

        for index in 0..self.levels.len() {
            let bits = self.levels[index].bits;

            let live = match index.checked_sub(1) {
                None => brick_starts(bounds, position, bits, FINE_BITS)
                    .any(|start| self.cells[self.brick(start)] != 0),

                Some(finer) => {
                    let finer = &self.levels[finer];

                    brick_starts(bounds, position, bits, finer.bits)
                        .any(|start| !finer.is_empty(start))
                }
            };

            if live {
                return;
            }

            self.levels[index].set(position, false);
        }
    }

    /// The index of the finest brick holding the cell at `position`.
    #[inline]
    fn brick(&self, position: TyVector3U32) -> usize {
        brick_index(position, FINE_BITS, self.counts)
    }
}

/// One coarser brick side's bits.
#[derive(Clone, Debug, PartialEq)]
struct Level {
    /// The log2 of the brick side.
    bits: u32,

    /// The bricks along each axis.
    counts: [u32; 3],

    /// A bit per brick in raster order with x outermost, set where the brick
    /// holds a live cell.
    words: Vec<u64>,
}

impl Level {
    /// The level of a grid of `bounds` with no live cell.
    fn new(bounds: TyVector3U32, bits: u32) -> Self {
        let counts = bounds.to_array().map(|side| side.div_ceil(1 << bits));
        let bricks = counts
            .iter()
            .map(|&count| count as usize)
            .product::<usize>();

        Level {
            bits,
            counts,
            words: vec![0; bricks.div_ceil(64)],
        }
    }

    /// Whether the brick holding the cell at `position` holds no live cell.
    #[inline]
    fn is_empty(&self, position: TyVector3U32) -> bool {
        let brick = brick_index(position, self.bits, self.counts);

        self.words[brick / 64] & (1 << (brick % 64)) == 0
    }

    /// Marks the brick holding the cell at `position` as holding a live cell
    /// or none.
    fn set(&mut self, position: TyVector3U32, live: bool) {
        let brick = brick_index(position, self.bits, self.counts);
        let bit = 1 << (brick % 64);

        if live {
            self.words[brick / 64] |= bit;
        } else {
            self.words[brick / 64] &= !bit;
        }
    }
}

/// The index of the brick of side `1 << bits` holding the cell at
/// `position`, among `counts` bricks along each axis in raster order with x
/// outermost.
#[inline]
fn brick_index(position: TyVector3U32, bits: u32, counts: [u32; 3]) -> usize {
    let [x, y, z] = position
        .to_array()
        .map(|coordinate| (coordinate >> bits) as usize);

    (x * counts[1] as usize + y) * counts[2] as usize + z
}

/// The bit of the cell at `position` in its finest brick's word.
#[inline]
fn cell_bit(position: TyVector3U32) -> u64 {
    let side = 1 << FINE_BITS;
    let [x, y, z] = position.to_array().map(|coordinate| coordinate % side);

    1 << ((x * side + y) * side + z)
}

/// The min corners of the bricks of side `1 << step` within the brick of side
/// `1 << bits` holding the cell at `position`, in a grid of `bounds`.
fn brick_starts(
    bounds: TyVector3U32,
    position: TyVector3U32,
    bits: u32,
    step: u32,
) -> impl Iterator<Item = TyVector3U32> {
    let side = 1 << bits;
    let min = position
        .to_array()
        .map(|coordinate| coordinate & !(side - 1));
    let max: [u32; 3] = array::from_fn(|axis| (min[axis] + side).min(bounds.to_array()[axis]));
    let range = move |axis: usize| (min[axis]..max[axis]).step_by(1 << step);

    range(0).flat_map(move |x| {
        range(1).flat_map(move |y| range(2).map(move |z| TyVector3U32::new(x, y, z)))
    })
}

#[cfg(test)]
mod tests {
    use crate::BrickMask;
    use ty_math::TyVector3U32;

    #[test]
    fn clearing_the_last_live_cell_empties_each_brick_that_held_it() {
        let bounds = TyVector3U32::new(70, 20, 20);
        let mut mask = BrickMask::new(bounds);
        let (near, far) = (TyVector3U32::new(1, 1, 1), TyVector3U32::new(65, 3, 3));

        mask.set_live(near);
        mask.set_live(far);

        assert_eq!(mask.empty_side(far), None);
        assert_eq!(mask.empty_side(TyVector3U32::new(5, 1, 1)), Some(4));
        assert_eq!(mask.empty_side(TyVector3U32::new(17, 1, 1)), Some(16));

        mask.clear(bounds, far);

        assert!(!mask.is_live(far));
        assert_eq!(mask.empty_side(far), Some(64));
        assert!(mask.is_live(near));
        assert_eq!(mask.empty_side(near), None);
    }
}
