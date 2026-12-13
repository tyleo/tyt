use crate::operations::object::{LightRecord, SkyRecord, ViewRecord};
use branded_id::IdVec;
use ty_math::TySrgbU8;
use voxrender::{BRenderLight, BRenderView, RenderBloom, RenderOcclusion};

/// A whole render run. Its transforms stay in their configured shapes
/// because their frames need the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderRecord {
    /// The image width in pixels.
    pub width: u32,

    /// The image height in pixels.
    pub height: u32,

    /// The color under the pixels no ray hits, or `None` to leave them
    /// transparent. A run with a sky takes none.
    pub background: Option<TySrgbU8>,

    /// The sky the views see where their rays leave the scene and that the
    /// reflections read, or `None` for none.
    pub sky: Option<SkyRecord>,

    /// The occlusion the render shades with.
    pub occlusion: RenderOcclusion,

    /// The uniform scale on the document's meters.
    pub scene_scale: f64,

    /// The halo over the emissive term.
    pub bloom: RenderBloom,

    /// The views by id.
    pub views: IdVec<BRenderView, ViewRecord>,

    /// The lights by id.
    pub lights: IdVec<BRenderLight, LightRecord>,
}
