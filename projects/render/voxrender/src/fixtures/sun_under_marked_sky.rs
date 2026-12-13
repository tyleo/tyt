use crate::{RenderLight, RenderScene, RenderShadow, fixtures::marked_sky};
use ty_math::{TyLinSrgbF64, TyQuaternionExt, TyQuaternionF64, TyVector3Ext, TyVector3F64};

/// Lights `scene` with a sun at `azimuth` degrees from +Z toward +X and
/// `elevation` degrees toward +Y, casting `shadow`, and a dim hemisphere
/// light. The scene takes the marked sky, whose sprite follows the sun.
pub fn sun_under_marked_sky(
    scene: &mut RenderScene,
    azimuth: f64,
    elevation: f64,
    shadow: RenderShadow,
) {
    let from = TyVector3F64::from_azimuth_elevation(azimuth.to_radians(), elevation.to_radians());

    let sun_id = scene
        .retain_light(RenderLight::Directional {
            rotation: TyQuaternionF64::from_look_direction(-from, TyVector3F64::Y).unwrap(),
            color: TyLinSrgbF64::new(1.0, 0.95, 0.85),
            strength: 3.0,
            shadow,
        })
        .unwrap();

    scene
        .retain_light(RenderLight::Hemisphere {
            sky: TyLinSrgbF64::new(0.3, 0.38, 0.5),
            ground: TyLinSrgbF64::new(0.12, 0.1, 0.08),
            strength: 1.0,
        })
        .unwrap();

    scene.set_sky(Some(marked_sky(sun_id))).unwrap();
}
