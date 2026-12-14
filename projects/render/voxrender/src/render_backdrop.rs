use crate::{BRenderView, Error, RenderScene, RenderViewRays, Result};
use branded_id::U32Id;
use ty_math::TySrgbU8;

/// A view's backdrop: the sky's color along each pixel center's ray, as
/// drawn. Rows run top to bottom and pixels left to right within a row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderBackdrop {
    width: u32,

    height: u32,

    pixels: Vec<TySrgbU8>,
}

impl RenderBackdrop {
    /// The backdrop of view `view_id` over a `width` by `height` image, or
    /// `None` when the scene has no sky. Each pixel takes
    /// [`RenderSky::backdrop_color`](crate::RenderSky::backdrop_color) along
    /// its ray from [`RenderViewRays`]. Errors if the view is not one of the
    /// scene's or a side is zero.
    pub fn from_view(
        scene: &RenderScene,
        view_id: U32Id<BRenderView>,
        width: u32,
        height: u32,
    ) -> Result<Option<Self>> {
        let Some(view) = scene.view(view_id) else {
            return Err(Error::UnknownView { view_id });
        };

        if width == 0 || height == 0 {
            return Err(Error::ImageSide { width, height });
        }

        let Some(sky) = scene.sky() else {
            return Ok(None);
        };

        let rotations = scene.sky_sprite_rotations();
        let rays = RenderViewRays::new(view, width, height);

        let pixels = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| sky.backdrop_color(rays.ray(x, y).direction, &rotations))
            .collect();

        Ok(Some(RenderBackdrop {
            width,
            height,
            pixels,
        }))
    }

    /// The width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The pixel at column `x` of row `y`, or `None` outside the backdrop.
    pub fn pixel(&self, x: u32, y: u32) -> Option<TySrgbU8> {
        (x < self.width && y < self.height)
            .then(|| self.pixels[y as usize * self.width as usize + x as usize])
    }

    /// Every pixel in row-major order.
    pub fn pixels(&self) -> &[TySrgbU8] {
        &self.pixels
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        BRenderView, Error, RenderBackdrop, RenderLight, RenderProjection, RenderScene,
        RenderShadow, RenderView, RenderViewRays, fixtures::marked_sky,
    };
    use branded_id::U32Id;
    use ty_math::{TyLinSrgbF64, TyPoseF64, TyQuaternionExt, TyQuaternionF64, TyVector3F64};

    /// A scene under the marked sky, its sun ahead and up to the right, and
    /// a view at the origin looking along `forward`.
    fn sky_scene(forward: TyVector3F64) -> (RenderScene, U32Id<BRenderView>) {
        let mut scene = RenderScene::default();

        let toward = TyVector3F64::new(0.3, 0.4, -1.0).normalize();
        let sun_id = scene
            .retain_light(RenderLight::Directional {
                rotation: TyQuaternionF64::from_look_direction(-toward, TyVector3F64::Y).unwrap(),
                color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
                strength: 3.0,
                shadow: RenderShadow::None,
            })
            .unwrap();

        scene.set_sky(Some(marked_sky(sun_id))).unwrap();

        let view_id = scene
            .retain_view(RenderView {
                pose: TyPoseF64::new(
                    TyVector3F64::ZERO,
                    TyQuaternionF64::from_look_direction(forward, TyVector3F64::Y).unwrap(),
                ),
                projection: RenderProjection::from_fov(1.2, 48, 32).unwrap(),
            })
            .unwrap();

        (scene, view_id)
    }

    #[test]
    fn each_pixel_shows_the_sky_along_its_ray() {
        let (scene, view_id) = sky_scene(TyVector3F64::new(0.2, 0.3, -1.0));
        let backdrop = RenderBackdrop::from_view(&scene, view_id, 48, 32)
            .unwrap()
            .unwrap();

        assert_eq!((backdrop.width(), backdrop.height()), (48, 32));
        assert_eq!(backdrop.pixels().len(), 48 * 32);
        assert_eq!(backdrop.pixel(48, 0), None);

        let sky = scene.sky().unwrap();
        let rotations = scene.sky_sprite_rotations();
        let view = scene.view(view_id).unwrap();
        let rays = RenderViewRays::new(view, 48, 32);

        for y in 0..32 {
            for x in 0..48 {
                assert_eq!(
                    backdrop.pixel(x, y),
                    Some(sky.backdrop_color(rays.ray(x, y).direction, &rotations))
                );
            }
        }
    }

    #[test]
    fn the_sun_shows_where_its_light_comes_from() {
        let toward = TyVector3F64::new(0.3, 0.4, -1.0).normalize();
        let (scene, view_id) = sky_scene(toward);
        let backdrop = RenderBackdrop::from_view(&scene, view_id, 48, 32)
            .unwrap()
            .unwrap();

        // The view looks straight at the sun, whose center pixel is opaque.
        let sky = scene.sky().unwrap();
        let sprite = &sky.sprites()[0];
        let center = sky
            .sprite_pixel(0, sprite.side / 2, sprite.side / 2)
            .unwrap();
        assert_eq!(center.alpha, 255);

        let shown = backdrop.pixel(24, 16).unwrap();
        assert_eq!(
            (shown.red, shown.green, shown.blue),
            (center.red, center.green, center.blue)
        );
    }

    #[test]
    fn a_scene_without_a_sky_has_no_backdrop() {
        let (mut scene, view_id) = sky_scene(-TyVector3F64::Z);
        scene.set_sky(None).unwrap();

        assert_eq!(RenderBackdrop::from_view(&scene, view_id, 4, 4), Ok(None));
        assert_eq!(
            RenderBackdrop::from_view(&scene, view_id, 0, 4),
            Err(Error::ImageSide {
                width: 0,
                height: 4
            })
        );
        assert_eq!(
            RenderBackdrop::from_view(&scene, U32Id::from_u32(9), 4, 4),
            Err(Error::UnknownView {
                view_id: U32Id::from_u32(9)
            })
        );
    }
}
