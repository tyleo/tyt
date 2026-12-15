use crate::{
    Error, Result,
    operations::object::{
        LightRecord, NodeFrames, RenderElement, RenderRecord, resolve_light_pose,
        resolve_light_position, resolve_light_rotation, resolve_view,
    },
    utilities::{node_paths, object_paths, select_objects},
};
use branded_id::{IteratorExt, U32Id};
use std::{borrow::Borrow, collections::HashSet};
use ty_math::{TyAngleUnit, TyBoundsF64, TyPoseF64};
use voxcore::{BVoxObject, VoxExt, VoxMain};
use voxrender::{BRenderLight, BRenderPlacement, RenderLight, RenderScene, RenderView};

/// Each view of `record` beside its lights, resolved against the objects
/// `object_ids` of `main` as `scenes` place them. A view's subject bounds every
/// scene's placements of it, so one framing holds them all. The scenes arrive
/// one at a time, and none is held past its bounds. The transforms resolve in
/// the order subject bounds, view, then lights, so a `camera`-frame light
/// follows each view. Errors if a view's `select` matches none of the rendered
/// objects, a scene errors, or a transform cannot resolve.
pub fn resolve_render_views<T: VoxExt, S: Borrow<RenderScene>>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    record: &RenderRecord,
    scenes: impl IntoIterator<Item = Result<S>>,
) -> Result<Vec<(RenderView, Vec<RenderLight>)>> {
    let subjects = record
        .views
        .iter()
        .map(|view_record| {
            subject_objects(main, object_ids, &view_record.name, &view_record.select)
        })
        .collect::<Result<Vec<_>>>()?;

    let mut bounds: Vec<Option<TyBoundsF64>> = vec![None; subjects.len()];

    for scene in scenes {
        let scene = scene?;

        for (subject, bounds) in subjects.iter().zip(&mut bounds) {
            let Some(placed) = placed_bounds(scene.borrow(), subject)? else {
                continue;
            };

            *bounds = Some(match bounds.take() {
                Some(bounds) => bounds.encapsulate(&placed),
                None => placed,
            });
        }
    }

    let node_frames = NodeFrames::new(main, record.scene_scale);

    record
        .views
        .iter()
        .zip(bounds)
        .map(|(view_record, subject)| {
            let view = resolve_view(
                &RenderElement::ViewTransform {
                    name: view_record.name.clone(),
                },
                &view_record.transform,
                &view_record.projection,
                subject.as_ref(),
                &node_frames,
                record.width,
                record.height,
            )?;

            let lights = record
                .lights
                .iter()
                .enumerate_ids()
                .map(|(light_id, light)| {
                    resolve_light(light_id, light, subject.as_ref(), &node_frames, &view.pose)
                })
                .collect::<Result<Vec<_>>>()?;

            Ok((view, lights))
        })
        .collect()
}

/// The rendered objects in the subject of view `name`: every one, or those
/// `select` matches when it is not empty. Errors if `select` matches none of
/// them.
fn subject_objects<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    name: &str,
    select: &[String],
) -> Result<HashSet<U32Id<BVoxObject>>> {
    let rendered: HashSet<U32Id<BVoxObject>> = object_ids.iter().copied().collect();

    if select.is_empty() {
        return Ok(rendered);
    }

    let matched: HashSet<_> = select_objects(main, select, &[])?
        .into_iter()
        .filter(|object_id| rendered.contains(object_id))
        .collect();

    if matched.is_empty() {
        let mut paths: Vec<String> = object_paths(main, &node_paths(main))
            .into_iter()
            .filter(|(object_id, _)| rendered.contains(object_id))
            .map(|(_, path)| path)
            .collect();
        paths.sort();
        paths.dedup();

        return Err(Error::render_record(
            RenderElement::ViewSelect {
                name: name.to_owned(),
            },
            format!(
                "matches none of the rendered objects, whose paths read {}",
                paths.join(", ")
            ),
        ));
    }

    Ok(matched)
}

/// The world bounds of `scene`'s placements of `subject`, or `None` where it
/// has no live voxel.
fn placed_bounds(
    scene: &RenderScene,
    subject: &HashSet<U32Id<BVoxObject>>,
) -> Result<Option<TyBoundsF64>> {
    let placement_ids: Vec<U32Id<BRenderPlacement>> = scene
        .iter_placements()
        .filter(|(_, placement)| subject.contains(&placement.object_id))
        .map(|(placement_id, _)| placement_id)
        .collect();

    Ok(scene.subject_bounds(&placement_ids)?)
}

/// The light `light_id` of the run resolved to world space for the view at
/// `view` over `subject`.
fn resolve_light(
    light_id: U32Id<BRenderLight>,
    light: &LightRecord,
    subject: Option<&TyBoundsF64>,
    node_frames: &NodeFrames,
    view: &TyPoseF64,
) -> Result<RenderLight> {
    let element = RenderElement::LightTransform { light_id };

    Ok(match light {
        LightRecord::Directional {
            transform,
            shadow,
            color,
            strength,
        } => RenderLight::Directional {
            rotation: resolve_light_rotation(&element, transform, node_frames, view)?,
            color: *color,
            strength: *strength,
            shadow: *shadow,
        },

        LightRecord::Point {
            transform,
            shadow,
            color,
            strength,
            range,
        } => RenderLight::Point {
            position: resolve_light_position(&element, transform, subject, node_frames, view)?,
            color: *color,
            strength: *strength,
            range: *range,
            shadow: *shadow,
        },

        LightRecord::Spot {
            transform,
            shadow,
            color,
            strength,
            range,
            inner_cone,
            outer_cone,
        } => {
            let pose = resolve_light_pose(&element, transform, subject, node_frames, view)?;

            RenderLight::Spot {
                position: pose.position,
                rotation: pose.rotation,
                color: *color,
                strength: *strength,
                range: *range,
                inner_cone: TyAngleUnit::Degrees.to_radians(*inner_cone),
                outer_cone: TyAngleUnit::Degrees.to_radians(*outer_cone),
                shadow: *shadow,
            }
        }

        LightRecord::Hemisphere {
            sky,
            ground,
            strength,
        } => RenderLight::Hemisphere {
            sky: *sky,
            ground: *ground,
            strength: *strength,
        },
    })
}
