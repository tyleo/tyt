use crate::{
    Result,
    operations::object::{NodeFrames, RenderRecord, check_record, resolve_light, resolve_sky},
};
use branded_id::{IdVec, IteratorExt, U32Id};
use ty_math::{TyBoundsF64, TyPoseF64};
use voxrender::{BRenderLight, RenderScene};

/// The lights and sky `record` places over a subject whose live voxels span
/// `subject`, seen from `view`, in a scene that holds nothing else. Errors
/// as [`render`](crate::operations::object::render) does on the record,
/// and if a light's transform takes a node's frame.
pub fn render_rig(
    record: &RenderRecord,
    subject: &TyBoundsF64,
    view: &TyPoseF64,
) -> Result<RenderScene> {
    check_record(record)?;

    let mut scene = RenderScene::default();
    let node_frames = NodeFrames::default();

    let light_ids: IdVec<BRenderLight, U32Id<BRenderLight>> = (record.lights.iter())
        .enumerate_ids()
        .map(|(light_id, light)| {
            let light = resolve_light(light_id, light, Some(subject), &node_frames, view)?;

            Ok(scene.retain_light(light)?)
        })
        .collect::<Result<Vec<_>>>()?
        .into();

    if let Some(sky) = &record.sky {
        scene.set_sky(Some(resolve_sky(sky, &light_ids)?))?;
    }

    Ok(scene)
}
