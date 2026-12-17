use crate::{RenderHit, placement_bounds, shadow_origin};
use branded_id::U32Id;
use voxrender::{
    BRenderPlacement, Error, RenderGridRay, RenderScene, Result, ShadowTarget, grid_point,
    grid_vector, quantize_direction, quantize_point,
};

/// [`shadow_rays`](crate::shadow_rays) for `placements` alone, each ray
/// paired with its placement.
pub fn shadow_rays_among(
    scene: &RenderScene,
    hit: &RenderHit,
    across: [i64; 2],
    target: &ShadowTarget,
    placements: impl IntoIterator<Item = U32Id<BRenderPlacement>>,
) -> Result<Vec<(U32Id<BRenderPlacement>, RenderGridRay)>> {
    let (origin, world) = shadow_origin(scene, hit, across);

    placements
        .into_iter()
        .map(|other_id| {
            let other = scene
                .placement(other_id)
                .expect("a ray's placement is one of the scene's");
            let bounds = placement_bounds(scene, other);
            let quantize = |point| {
                quantize_point(grid_point(&other.transform, point), bounds).ok_or(
                    Error::GridRange {
                        placement_id: other_id,
                    },
                )
            };

            let start = if other_id == hit.placement_id {
                origin
            } else {
                quantize(world)?
            };

            let ray = match *target {
                ShadowTarget::Direction(direction) => RenderGridRay {
                    origin: start,
                    direction: quantize_direction(grid_vector(&other.transform, direction)),
                    end: None,
                },

                ShadowTarget::Position(position) => {
                    RenderGridRay::toward(start, quantize(position)?)
                }
            };

            Ok((other_id, ray))
        })
        .collect()
}
