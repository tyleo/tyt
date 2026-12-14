use std::result::Result as StdResult;
use ty_math::TyBoundsF64;
use voxrender::{RenderScene, RenderView};

/// What lights a model in place of vxl's studio rig, and the sky over it:
/// from the bounds of the model's live voxels and vxl's hero view of it, a
/// scene that holds only lights and a sky. `None` keeps the studio rig and
/// no sky. An error says why the model has neither.
pub type ModelLook<'a> =
    &'a dyn Fn(&TyBoundsF64, &RenderView) -> StdResult<Option<RenderScene>, String>;
