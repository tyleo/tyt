use std::{path::Path, result::Result as StdResult, sync::Arc};
use ty_math::TyBoundsF64;
use voxrender::{RenderScene, RenderView};

/// What lights each of a gallery's models and the sky over it, as a
/// [`ModelLook`](voxrender_wgpu::ModelLook) does, from the model's path.
pub type GalleryLook = Arc<
    dyn Fn(&Path, &TyBoundsF64, &RenderView) -> StdResult<Option<RenderScene>, String>
        + Send
        + Sync,
>;
