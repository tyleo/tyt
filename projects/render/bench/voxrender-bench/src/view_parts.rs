use crate::{GatedQueue, LitLayout, ObjectQuads, Result, TileScene};
use ty_math::TyVector3F64;
use wgpu::{Buffer, Device};

/// What gives a [`BoxView`](crate::BoxView) the parts of it a baked file
/// can hold.
pub trait ViewParts {
    /// Each page's lit words, from the arguments
    /// [`lit_buffers`](crate::lit_buffers()) takes and as it gives them.
    fn lit(
        &mut self,
        device: &Device,
        queue: &GatedQueue,
        tiles: &TileScene,
        layout: &LitLayout,
        toward: Option<TyVector3F64>,
    ) -> Result<Vec<Buffer>>;

    /// Each object's quads, from the arguments
    /// [`tile_quads`](crate::tile_quads()) takes and as it gives them.
    fn quads(
        &mut self,
        tiles: &TileScene,
        reach: Option<&dyn Fn(u32) -> f64>,
    ) -> Result<Vec<ObjectQuads>>;
}
