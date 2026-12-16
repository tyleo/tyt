use crate::{Error, LampShading, Result, ViewLamp};
use std::collections::BTreeMap;
use ty_math::{TyLinSrgbF64, TyVector3F64};
use voxrender::{RenderLight, RenderShadow};

/// What a view's faces shade under: a scene's sun, its point and spot
/// lights, and the sum of its hemispheres.
pub struct ViewLights {
    /// The unit direction toward the sun and its light, for a scene with
    /// one.
    pub sun: Option<(TyVector3F64, TyLinSrgbF64)>,

    /// The unit direction toward the sun, for a sun that casts its shadow
    /// per corner. A sun without a shadow lights every face that faces it.
    pub shadow: Option<TyVector3F64>,

    /// The point and spot lights, with each one's index among the scene's
    /// lights.
    pub lamps: Vec<(usize, ViewLamp)>,

    /// The hemispheres' light from above.
    pub sky: TyLinSrgbF64,

    /// The hemispheres' light from below.
    pub ground: TyLinSrgbF64,
}

impl ViewLights {
    /// Errors if `lights` holds more than one directional light, or a light
    /// whose shadow falls per pixel or per face.
    pub fn new(lights: &[RenderLight]) -> Result<Self> {
        let black = TyLinSrgbF64::new(0.0, 0.0, 0.0);

        let mut view = ViewLights {
            sun: None,
            shadow: None,
            lamps: Vec::new(),
            sky: black,
            ground: black,
        };

        for (index, light) in lights.iter().enumerate() {
            let corner = |shadow| match shadow {
                RenderShadow::None => Ok(false),
                RenderShadow::PerCorner => Ok(true),

                RenderShadow::PerPixel | RenderShadow::PerFace => Err(Error::UndrawnShadow {
                    light: index,
                    shadow,
                }),
            };

            match *light {
                RenderLight::Directional {
                    rotation,
                    color,
                    strength,
                    shadow,
                } => {
                    if view.sun.is_some() {
                        return Err(Error::SecondSun);
                    }

                    let toward = rotation * TyVector3F64::Z;

                    view.sun = Some((toward, color * strength));
                    view.shadow = corner(shadow)?.then_some(toward);
                }

                RenderLight::Point {
                    position,
                    color,
                    strength,
                    range,
                    shadow,
                } => view.lamps.push((
                    index,
                    ViewLamp {
                        position,
                        light: color * strength,
                        range,
                        cone: None,
                        shadow: corner(shadow)?,
                        baked: false,
                    },
                )),

                RenderLight::Spot {
                    position,
                    rotation,
                    color,
                    strength,
                    range,
                    inner_cone,
                    outer_cone,
                    shadow,
                } => view.lamps.push((
                    index,
                    ViewLamp {
                        position,
                        light: color * strength,
                        range,
                        cone: Some((rotation * -TyVector3F64::Z, inner_cone, outer_cone)),
                        shadow: corner(shadow)?,
                        baked: false,
                    },
                )),

                RenderLight::Hemisphere {
                    sky,
                    ground,
                    strength,
                } => {
                    view.sky += sky * strength;
                    view.ground += ground * strength;
                }
            }
        }

        Ok(view)
    }

    /// The lights with each lamp shaded as `shadings` holds for its index
    /// among the scene's lights, else as `shading`. Each lamp of
    /// [`new`](Self::new) shades per pixel. Errors if `shadings` holds an
    /// index with no lamp.
    pub fn shaded(
        mut self,
        shading: LampShading,
        shadings: &BTreeMap<usize, LampShading>,
    ) -> Result<Self> {
        if let Some(&light) =
            (shadings.keys()).find(|&&light| !self.lamps.iter().any(|&(index, _)| index == light))
        {
            return Err(Error::ShadedNonLamp { light });
        }

        for (index, lamp) in &mut self.lamps {
            lamp.baked = shadings.get(index).copied().unwrap_or(shading) == LampShading::Baked;
        }

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ty_math::TyQuaternionF64;

    /// A directional light that casts `shadow`.
    fn sun(shadow: RenderShadow) -> RenderLight {
        RenderLight::Directional {
            rotation: TyQuaternionF64::IDENTITY,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength: 1.0,
            shadow,
        }
    }

    #[test]
    fn a_sun_fills_its_shadow_where_it_casts_one_per_corner() {
        let corner = ViewLights::new(&[sun(RenderShadow::PerCorner)]).unwrap();
        let none = ViewLights::new(&[sun(RenderShadow::None)]).unwrap();

        assert_eq!(corner.shadow, Some(TyVector3F64::Z));
        assert!(none.sun.is_some());
        assert_eq!(none.shadow, None);
    }

    #[test]
    fn a_point_or_spot_light_draws_as_a_lamp() {
        let point = RenderLight::Point {
            position: TyVector3F64::Y,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength: 2.0,
            range: Some(3.0),
            shadow: RenderShadow::PerCorner,
        };
        let spot = RenderLight::Spot {
            position: TyVector3F64::Y,
            rotation: TyQuaternionF64::IDENTITY,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength: 1.0,
            range: None,
            inner_cone: 0.1,
            outer_cone: 0.2,
            shadow: RenderShadow::None,
        };

        let lights = ViewLights::new(&[sun(RenderShadow::None), point, spot]).unwrap();
        let [(1, point), (2, spot)] = lights.lamps.as_slice() else {
            panic!("the view keeps both lamps");
        };

        assert_eq!(point.light, TyLinSrgbF64::new(2.0, 2.0, 2.0));
        assert!(point.shadow && point.cone.is_none());
        assert_eq!(spot.cone, Some((-TyVector3F64::Z, 0.1, 0.2)));
        assert!(!spot.shadow);
    }

    #[test]
    fn a_lamp_takes_its_own_shading_over_the_default() {
        let point = |strength| RenderLight::Point {
            position: TyVector3F64::Y,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength,
            range: None,
            shadow: RenderShadow::None,
        };

        let scene = [sun(RenderShadow::None), point(1.0), point(2.0)];
        let shadings = BTreeMap::from([(2, LampShading::PerPixel)]);

        let lights = ViewLights::new(&scene)
            .unwrap()
            .shaded(LampShading::Baked, &shadings)
            .unwrap();

        let baked: Vec<_> = lights.lamps.iter().map(|(_, lamp)| lamp.baked).collect();

        assert_eq!(baked, [true, false]);

        let sun_shaded = BTreeMap::from([(0, LampShading::Baked)]);

        assert!(matches!(
            ViewLights::new(&scene)
                .unwrap()
                .shaded(LampShading::PerPixel, &sun_shaded),
            Err(Error::ShadedNonLamp { light: 0 })
        ));
    }

    #[test]
    fn a_light_a_view_cannot_draw_errors() {
        for shadow in [RenderShadow::PerPixel, RenderShadow::PerFace] {
            assert!(matches!(
                ViewLights::new(&[sun(shadow)]),
                Err(Error::UndrawnShadow { light: 0, .. })
            ));
        }

        let two = [sun(RenderShadow::None), sun(RenderShadow::PerCorner)];

        assert!(matches!(ViewLights::new(&two), Err(Error::SecondSun)));
    }
}
