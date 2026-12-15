use crate::{Error, Result};
use ty_math::{TyLinSrgbF64, TyVector3F64};
use voxrender::{RenderLight, RenderShadow};

/// What a view's faces shade under: a scene's sun and the sum of its
/// hemispheres.
pub struct ViewLights {
    /// The unit direction toward the sun and its light, for a scene with
    /// one.
    pub sun: Option<(TyVector3F64, TyLinSrgbF64)>,

    /// The unit direction toward the sun, for a sun that casts its shadow
    /// per corner. A sun without a shadow lights every face that faces it.
    pub shadow: Option<TyVector3F64>,

    /// The hemispheres' light from above.
    pub sky: TyLinSrgbF64,

    /// The hemispheres' light from below.
    pub ground: TyLinSrgbF64,
}

impl ViewLights {
    /// Errors if `lights` holds a point or spot light, more than one
    /// directional light, or a directional light whose shadow falls per
    /// pixel or per face.
    pub fn new(lights: &[RenderLight]) -> Result<Self> {
        let black = TyLinSrgbF64::new(0.0, 0.0, 0.0);

        let mut view = ViewLights {
            sun: None,
            shadow: None,
            sky: black,
            ground: black,
        };

        for (index, light) in lights.iter().enumerate() {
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

                    view.shadow = match shadow {
                        RenderShadow::None => None,
                        RenderShadow::PerCorner => Some(toward),

                        RenderShadow::PerPixel | RenderShadow::PerFace => {
                            return Err(Error::UndrawnShadow { shadow });
                        }
                    };
                }

                RenderLight::Hemisphere {
                    sky,
                    ground,
                    strength,
                } => {
                    view.sky += sky * strength;
                    view.ground += ground * strength;
                }

                RenderLight::Point { .. } | RenderLight::Spot { .. } => {
                    return Err(Error::UndrawnLight { light: index });
                }
            }
        }

        Ok(view)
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
    fn a_light_a_view_cannot_draw_errors() {
        for shadow in [RenderShadow::PerPixel, RenderShadow::PerFace] {
            assert!(matches!(
                ViewLights::new(&[sun(shadow)]),
                Err(Error::UndrawnShadow { .. })
            ));
        }

        let two = [sun(RenderShadow::None), sun(RenderShadow::PerCorner)];

        assert!(matches!(ViewLights::new(&two), Err(Error::SecondSun)));
    }
}
