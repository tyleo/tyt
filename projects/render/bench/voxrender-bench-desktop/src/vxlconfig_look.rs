use std::{
    path::{self, Path},
    result::Result as StdResult,
};
use ty_math::TyBoundsF64;
use voxrender::{RenderScene, RenderView};
use voxsmith::operations::object::render_rig;
use vxl::commands::profile_render_record;

/// The render profile a model's `.vxlconfig` lights it and lays its sky
/// with for the bench.
const PROFILE: &str = "gallery";

/// The lights and sky of the `gallery` render profile over the model at
/// `path`, for the model's live voxels' `bounds` and vxl's hero view of
/// it, or `None` where no `.vxlconfig` over the model holds the profile.
/// Errors with why the profile does not load or resolve.
pub fn vxlconfig_look(
    path: &Path,
    bounds: &TyBoundsF64,
    view: &RenderView,
) -> StdResult<Option<RenderScene>, String> {
    let failed = |error: &dyn ToString| {
        format!(
            "its `.vxlconfig`'s `{PROFILE}` profile failed: {}",
            error.to_string()
        )
    };

    let path = path::absolute(path).map_err(|error| failed(&error))?;
    let directory = path.parent().expect("a file's absolute path has a parent");

    let Some(record) = profile_render_record(directory, PROFILE).map_err(|error| failed(&error))?
    else {
        return Ok(None);
    };

    render_rig(&record, bounds, &view.pose)
        .map(Some)
        .map_err(|error| failed(&error))
}
