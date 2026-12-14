use crate::{
    Result,
    operations::object::{
        LightRecord, NodeFrames, RenderElement, resolve_light_pose, resolve_light_position,
        resolve_light_rotation,
    },
};
use branded_id::U32Id;
use ty_math::{TyAngleUnit, TyBoundsF64, TyPoseF64};
use voxrender::{BRenderLight, RenderLight};

/// The light `light_id` of the run resolved to world space for the view at
/// `view` over `subject`.
pub fn resolve_light(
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
