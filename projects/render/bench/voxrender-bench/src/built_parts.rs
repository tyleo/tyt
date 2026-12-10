use crate::{
    GatedQueue, LitLayout, ObjectQuads, Result, TileScene, ViewParts, lit_buffers, tile_quads,
};
use ty_math::TyVector3F64;
use wgpu::{Buffer, Device};

/// A view's parts as its scene's tiles build them.
pub struct BuiltParts;

impl ViewParts for BuiltParts {
    fn lit(
        &mut self,
        device: &Device,
        queue: &GatedQueue,
        tiles: &TileScene,
        layout: &LitLayout,
        toward: Option<TyVector3F64>,
    ) -> Result<Vec<Buffer>> {
        lit_buffers(device, queue, tiles, layout, toward)
    }

    fn quads(
        &mut self,
        tiles: &TileScene,
        reach: Option<&dyn Fn(u32) -> f64>,
    ) -> Result<Vec<ObjectQuads>> {
        Ok(tile_quads(tiles, reach))
    }
}
