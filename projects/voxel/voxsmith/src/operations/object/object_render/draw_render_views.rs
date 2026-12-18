use crate::{
    Error, Result,
    operations::object::{
        BackgroundRecord, RenderElement, RenderRecord, RenderedView, SkyBackgroundRecord,
        SkyRecord, SkySpritePlacement, resolve_rotation,
    },
};
use branded_id::{IdVec, U32Id};
use ty_math::{TyAngleUnit, TySrgbU8, TyVector3F64};
use voxrender::{
    BRenderLight, BRenderView, Render, RenderBackdrop, RenderLight, RenderOutput, RenderScene,
    RenderSky, RenderSkySprite, RenderSkySpritePlacement, RenderView,
};

/// Draws `scene`, which holds no light, view, or sky, through `views`, each
/// beside its lights, under `record` through `dependencies`, one image per
/// view. Each image lies over the background's color, or over the view's
/// backdrop under a sky of an image or with sprites. The scene ends as it
/// began, unless an error leaves the run's lights, views, or sky in it.
pub fn draw_render_views<D: Render>(
    dependencies: &D,
    scene: &mut RenderScene,
    views: &[(RenderView, Vec<RenderLight>)],
    record: &RenderRecord,
) -> Result<IdVec<BRenderView, RenderedView>> {
    // The lights keep their scene ids from view to view, each posed for the
    // view that renders, so a sprite follows the same light in every view.
    let (_, first_lights) = views.first().expect("the record holds a view");

    let light_ids: IdVec<BRenderLight, U32Id<BRenderLight>> = first_lights
        .iter()
        .map(|&light| Ok(scene.retain_light(light)?))
        .collect::<Result<Vec<_>>>()?
        .into();

    if let BackgroundRecord::Sky(sky) = &record.background {
        scene.set_sky(Some(render_sky(sky, &light_ids)?))?;
    }

    let mut outputs = IdVec::with_capacity(views.len());
    let mut view_ids = Vec::with_capacity(views.len());

    for (view, lights) in views {
        let view_id = scene.retain_view(*view)?;
        view_ids.push(view_id);

        for (&light_id, &light) in light_ids.iter().zip(lights) {
            scene.set_light(light_id, light)?;
        }

        let image = dependencies.render(
            scene,
            view_id,
            record.occlusion,
            record.bloom,
            record.width,
            record.height,
        )?;

        let image = match record.background.color() {
            Some(color) => RenderOutput::from_image(&image, color),

            None => {
                let backdrop =
                    RenderBackdrop::from_view(scene, view_id, record.width, record.height)?
                        .expect("a background of no one color is a sky");

                RenderOutput::from_image_over(&image, &backdrop)?
            }
        };

        outputs.push(RenderedView { view: *view, image });
    }

    for view_id in view_ids {
        scene.release_view(view_id)?;
    }

    // A sprite that follows a light holds it, so the sky goes first.
    scene.set_sky(None)?;

    for &light_id in light_ids.iter() {
        scene.release_light(light_id)?;
    }

    Ok(outputs)
}

/// The scene's form of `sky`, whose sprites follow the run's lights by
/// their scene ids in `light_ids`. Errors if a sprite's look-at aims at the
/// origin, or if [`RenderSky::new`] refuses a face or a sprite.
fn render_sky(
    sky: &SkyRecord,
    light_ids: &IdVec<BRenderLight, U32Id<BRenderLight>>,
) -> Result<RenderSky> {
    let sprites = (sky.sprites.iter().enumerate())
        .map(|(index, sprite)| {
            let placement = match sprite.placement {
                SkySpritePlacement::Rotation { rotation } => RenderSkySpritePlacement::Rotation {
                    rotation: resolve_rotation(&rotation, TyVector3F64::ZERO).ok_or_else(|| {
                        Error::render_record(
                            RenderElement::SkySprite { index },
                            "looks at the origin, where a sprite's rotation is read from",
                        )
                    })?,
                },

                SkySpritePlacement::Light { light_id } => RenderSkySpritePlacement::Light {
                    light_id: light_ids[light_id.to_usize_id()],
                },
            };

            Ok(RenderSkySprite {
                side: sprite.side,
                pixels: sprite.pixels.clone(),
                width: TyAngleUnit::Degrees.to_radians(sprite.width),
                placement,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(match &sky.background {
        SkyBackgroundRecord::Cube { face_width, faces } => RenderSky::new(
            *face_width,
            faces.clone(),
            sky.strength,
            sky.reflections,
            sprites,
        )?,

        SkyBackgroundRecord::Equirect { width, pixels } => RenderSky::equirect(
            *width,
            pixels.clone(),
            sky.strength,
            sky.reflections,
            sprites,
        )?,

        SkyBackgroundRecord::Color(color) => RenderSky::color(
            TySrgbU8::new(color.red, color.green, color.blue),
            sky.strength,
            sky.reflections,
            sprites,
        )?,
    })
}
