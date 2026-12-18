use crate::{BRenderMaterial, BrickMask, Error, Result};
use branded_id::{IdVec, IteratorExt, U32Id};
use ty_math::TyVector3U32;
use voxcore::{BVoxVoxel, VoxObject};

/// An object flattened for drawing: a dense grid of cells, each empty or
/// holding one material of the scene. A voxel at `p` fills the unit cube
/// with min corner `p` in grid units. A cell's id is voxcore's voxel id for
/// its position, so a cell shares its id with the voxel it mirrors.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderObject {
    name: String,

    bounds: TyVector3U32,

    voxels: IdVec<BVoxVoxel, Option<U32Id<BRenderMaterial>>>,

    bricks: BrickMask,
}

impl RenderObject {
    /// An empty grid of `bounds` named `name`. Errors if the grid would
    /// exceed [`MAX_GRID_CELLS`](VoxObject::MAX_GRID_CELLS).
    pub fn new(name: String, bounds: TyVector3U32) -> Result<Self> {
        let cells = VoxObject::volume_of(bounds);

        if cells > VoxObject::MAX_GRID_CELLS {
            return Err(Error::GridCellCap { cells });
        }

        Ok(RenderObject {
            name,
            bounds,
            voxels: IdVec::from(vec![None; cells as usize]),
            bricks: BrickMask::new(bounds),
        })
    }

    /// The display name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Renames the object.
    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    /// Grid size in voxels.
    #[inline]
    pub fn bounds(&self) -> TyVector3U32 {
        self.bounds
    }

    /// The id of the cell at `position`, or `None` outside the grid.
    #[inline]
    pub fn voxel_id(&self, position: TyVector3U32) -> Option<U32Id<BVoxVoxel>> {
        VoxObject::raster_id(self.bounds, position)
    }

    /// The position of the cell `id`, or `None` outside the grid. Inverse of
    /// [`voxel_id`](Self::voxel_id).
    pub fn voxel_position(&self, id: U32Id<BVoxVoxel>) -> Option<TyVector3U32> {
        VoxObject::raster_position(self.bounds, id)
    }

    /// The material the cell `id` holds, or `None` where the cell is empty
    /// or outside the grid.
    #[inline]
    pub fn voxel_material(&self, id: U32Id<BVoxVoxel>) -> Option<U32Id<BRenderMaterial>> {
        self.voxels.get(id.to_usize_id()).copied().flatten()
    }

    /// The side of the largest empty cube holding the cell at `position`, or
    /// `None` when the 4x4x4 cube holding it has a live cell. A cube's side
    /// can be 4, 16 or 64 cells. A cube starts at multiples of its side on
    /// each axis.
    #[inline]
    pub fn empty_side(&self, position: TyVector3U32) -> Option<u32> {
        self.bricks.empty_side(position)
    }

    /// Whether the cell at `position` within the grid holds a material. It
    /// reads a bit per cell, which costs less than
    /// [`voxel_material`](Self::voxel_material).
    #[inline]
    pub fn is_live_at(&self, position: TyVector3U32) -> bool {
        self.bricks.is_live(position)
    }

    /// Whether the cell `id` holds a material.
    #[inline]
    pub fn is_live(&self, id: U32Id<BVoxVoxel>) -> bool {
        self.voxel_material(id).is_some()
    }

    /// Writes the material the cell `id` holds, `None` to empty it. Errors,
    /// changing nothing, if `id` is outside the grid. A scene checks the
    /// material when it retains the object.
    pub fn set_voxel_material(
        &mut self,
        id: U32Id<BVoxVoxel>,
        material_id: Option<U32Id<BRenderMaterial>>,
    ) -> Result<()> {
        let Some(cell) = self.voxels.get_mut(id.to_usize_id()) else {
            return Err(Error::UnknownVoxel { voxel_id: id });
        };

        *cell = material_id;

        let position = self
            .voxel_position(id)
            .expect("a cell within the grid has a position");

        if material_id.is_some() {
            self.bricks.set_live(position);
        } else {
            self.bricks.clear(self.bounds, position);
        }

        Ok(())
    }

    /// Every live cell with its material, in raster order.
    pub fn iter_live(
        &self,
    ) -> impl Iterator<Item = (U32Id<BVoxVoxel>, U32Id<BRenderMaterial>)> + '_ {
        self.voxels
            .iter()
            .enumerate_ids()
            .filter_map(|(voxel_id, material_id)| {
                material_id.map(|material_id| (voxel_id, material_id))
            })
    }

    /// Number of live cells.
    pub fn live_count(&self) -> usize {
        self.voxels.iter().filter(|cell| cell.is_some()).count()
    }

    /// The min and max positions over the live cells, or `None` with none
    /// live.
    pub fn live_extent(&self) -> Option<(TyVector3U32, TyVector3U32)> {
        self.iter_live()
            .map(|(id, _)| {
                self.voxel_position(id)
                    .expect("a live cell is within the grid")
            })
            .fold(None, |extent, position| {
                Some(match extent {
                    None => (position, position),
                    Some((min, max)) => (min.min(position), max.max(position)),
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use crate::{Error, RenderObject};
    use branded_id::U32Id;
    use ty_math::TyVector3U32;

    #[test]
    fn cells_address_by_raster_id_and_hold_one_material() {
        let mut object = RenderObject::new("o".to_owned(), TyVector3U32::new(2, 3, 4)).unwrap();

        let position = TyVector3U32::new(1, 2, 3);
        let id = object.voxel_id(position).unwrap();

        assert_eq!(id, U32Id::from_u32(12 + 2 * 4 + 3));
        assert_eq!(object.voxel_position(id), Some(position));
        assert_eq!(object.voxel_id(TyVector3U32::new(2, 0, 0)), None);
        assert_eq!(object.voxel_position(U32Id::from_u32(24)), None);

        assert!(!object.is_live(id));
        assert_eq!(object.live_extent(), None);

        object
            .set_voxel_material(id, Some(U32Id::from_u32(7)))
            .unwrap();

        assert_eq!(object.voxel_material(id), Some(U32Id::from_u32(7)));
        assert_eq!(
            object.iter_live().collect::<Vec<_>>(),
            [(id, U32Id::from_u32(7))]
        );
        assert_eq!(object.live_count(), 1);
        assert_eq!(object.live_extent(), Some((position, position)));

        assert_eq!(
            object.set_voxel_material(U32Id::from_u32(24), None),
            Err(Error::UnknownVoxel {
                voxel_id: U32Id::from_u32(24)
            })
        );
    }

    #[test]
    fn a_grid_past_the_cell_cap_is_refused() {
        assert_eq!(
            RenderObject::new("o".to_owned(), TyVector3U32::new(1 << 10, 1 << 10, 1 << 8)),
            Err(Error::GridCellCap { cells: 1 << 28 })
        );
    }
}
