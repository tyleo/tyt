use crate::{
    BoxView, Error, Gpu, ModelBake, ModelTiles, Result, StaleBake, ViewOptions, model_rig,
};
use std::{path::Path, time::Instant};
use ty_math::{TyBoundsF64, TyQuaternionF64};
use voxrender::{RenderScene, RenderSky, RenderView};
use wgpu::TextureFormat;

/// A model's [`BoxView`] with what frames it, as a load gives them.
pub struct ModelView {
    pub boxes: BoxView,

    /// The world bounds of the model's live voxels.
    pub bounds: TyBoundsF64,

    /// vxl's hero view of the model for a square image.
    pub view: RenderView,

    /// The seconds the load spent on the model's tiles, then on its view.
    pub seconds: [f64; 2],

    /// Whether the model's baked file gave the view.
    pub baked: bool,

    /// Why the model's baked file gave no view, for a model with a stale
    /// one.
    pub stale: Option<StaleBake>,
}

impl ModelView {
    /// Loads the model at `path` and builds its view for a two-layer
    /// target of `format` whose width and height are `size`, drawn as
    /// `options` say, under `sky`. A sprite of `sky` that follows light `n`
    /// follows the studio rig's light `n`. The rig's sun is light 0. The
    /// scene keeps glass where the device draws it, and coarser copies where
    /// the options' detail is over zero. The load then saves the device's
    /// pipelines.
    ///
    /// A model's current [`ModelBake`] gives the view. A model with none,
    /// or with a stale one, builds from its document as
    /// [`ModelTiles::load`] and [`BoxView::new`] do. Errors as those two
    /// do, if a baked file does not read, if a sprite follows a light the
    /// rig lacks or one that isn't directional, and as
    /// [`SavedPipelines::save`](crate::SavedPipelines::save) does.
    pub fn load(
        gpu: &Gpu,
        path: &Path,
        format: TextureFormat,
        size: [u32; 2],
        options: &ViewOptions,
        sky: Option<RenderSky>,
    ) -> Result<Self> {
        let start = Instant::now();
        let glass = BoxView::draws_glass(&gpu.device);
        let coarser = options.detail > 0.0;

        let (bake, stale) = match ModelBake::open(path, glass, coarser) {
            Ok(bake) => (bake, None),
            Err(Error::StaleBake { stale, .. }) => (None, Some(stale)),
            Err(error) => return Err(error),
        };

        let baked = bake.is_some();

        let (boxes, bounds, view, tiled) = if let Some(mut bake) = bake {
            let tiled = start.elapsed().as_secs_f64();
            let sky = rig_sky(sky, &bake.bounds())?;
            let boxes = bake.boxes(gpu, format, size, options, sky)?;

            (boxes, bake.bounds(), bake.view(), tiled)
        } else {
            let mut model = ModelTiles::load(path, glass, coarser)?;
            let tiled = start.elapsed().as_secs_f64();

            model.tiles.set_sky(rig_sky(sky, &model.bounds)?);

            let boxes = BoxView::new(gpu, &model.tiles, model.bloom, format, size, options)?;

            (boxes, model.bounds, model.view, tiled)
        };

        if let Some(pipelines) = &gpu.pipelines {
            pipelines.save()?;
        }

        Ok(ModelView {
            boxes,
            bounds,
            view,
            seconds: [tiled, start.elapsed().as_secs_f64() - tiled],
            baked,
            stale,
        })
    }
}

/// `sky` with its sprites' rotations under the studio rig of a model whose
/// live voxels span `bounds`. Errors if a sprite follows a light the rig
/// lacks or one that isn't directional.
fn rig_sky(
    sky: Option<RenderSky>,
    bounds: &TyBoundsF64,
) -> Result<Option<(RenderSky, Vec<TyQuaternionF64>)>> {
    let Some(sky) = sky else {
        return Ok(None);
    };

    let (_, lights, _) = model_rig(bounds)?;
    let mut scene = RenderScene::default();

    for light in lights {
        scene.retain_light(light).map_err(Error::Render)?;
    }

    scene.set_sky(Some(sky.clone())).map_err(Error::Render)?;

    Ok(Some((sky, scene.sky_sprite_rotations())))
}
