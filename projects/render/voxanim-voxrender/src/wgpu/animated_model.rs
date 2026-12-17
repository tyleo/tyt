use crate::wgpu::ViewMovers;
use std::{path::Path, time::Instant};
use voxcore::VoxMain;
use voxrender::RenderSky;
use voxrender_wgpu::{BoxView, Gpu, ModelTiles, ModelView, Result, ViewOptions};
use wgpu::TextureFormat;

/// A model's view with what moves its placements to the poses of its
/// clips.
pub struct AnimatedModel {
    pub model: ModelView,

    /// The model's document, as [`ModelTiles::document`] holds it.
    pub document: VoxMain,

    /// `None` for a document with no clip.
    pub movers: Option<ViewMovers>,
}

impl AnimatedModel {
    /// Loads the view of the model at `path` from its document. Any baked
    /// file of the model goes unread. Where the document holds a clip, the
    /// view can move every placement. Errors as [`ModelTiles::load`] and
    /// [`ModelView::of_tiles`] do.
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
        let mut tiles = ModelTiles::load(path, glass, options.detail > 0.0)?;
        let tiled = start.elapsed().as_secs_f64();
        let movers = (tiles.document.clip_count() > 0).then(|| tiles.mark_movers());
        let mut model = ModelView::of_tiles(gpu, &mut tiles, format, size, options, sky)?;

        model.seconds[0] = tiled;

        let document = tiles.document;
        let movers = movers.map(|movers| ViewMovers::new(&document, movers));

        Ok(Self {
            model,
            document,
            movers,
        })
    }
}
