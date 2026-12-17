use branded_id::U32Id;
use ty_math::TyVector3U32;
use voxrender::RenderObject;

/// The log2 of a brick's side in cells.
const BRICK_BITS: u32 = 2;

/// Which bricks of 4x4x4 cells in an object's grid hold a live cell.
#[derive(Clone, Debug)]
pub struct BrickMask {
    /// The bricks along each axis.
    counts: [u32; 3],

    /// A bit per brick in raster order with x outermost, set where the brick
    /// holds a live cell.
    words: Vec<u64>,
}

impl BrickMask {
    /// The mask of `object`'s live cells.
    pub fn new(object: &RenderObject) -> Self {
        let bounds = object.bounds().to_array();
        let counts = bounds.map(|side| side.div_ceil(1 << BRICK_BITS));
        let bricks = counts
            .iter()
            .map(|&count| count as usize)
            .product::<usize>();

        let mut mask = BrickMask {
            counts,
            words: vec![0; bricks.div_ceil(64)],
        };

        // Cells lie in raster order with x outermost, so the id counts up
        // through the loops.
        let mut raster = 0;

        for x in 0..bounds[0] {
            for y in 0..bounds[1] {
                for z in 0..bounds[2] {
                    if object.voxel_material(U32Id::from_u32(raster)).is_some() {
                        let brick = mask.brick(TyVector3U32::new(x, y, z));

                        mask.words[brick / 64] |= 1 << (brick % 64);
                    }

                    raster += 1;
                }
            }
        }

        mask
    }

    /// Whether the brick holding the cell at `position` holds no live cell.
    pub fn is_empty(&self, position: TyVector3U32) -> bool {
        let brick = self.brick(position);

        self.words[brick / 64] & (1 << (brick % 64)) == 0
    }

    /// The index of the brick holding the cell at `position`.
    fn brick(&self, position: TyVector3U32) -> usize {
        let [x, y, z] = position
            .to_array()
            .map(|coordinate| coordinate >> BRICK_BITS);

        ((x as usize * self.counts[1] as usize) + y as usize) * self.counts[2] as usize + z as usize
    }
}
