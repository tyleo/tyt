use crate::{BMeshTexture, BMeshUvStream};
use branded_id::{U32Id, soa::IdRemap};

/// A reference to a texture as a material or property draws it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct MeshTextureRef {
    /// The texture sampled.
    pub texture_id: U32Id<BMeshTexture>,

    /// The UV stream of each primitive drawing the material that the
    /// texture is sampled through.
    pub uv_stream_id: U32Id<BMeshUvStream>,
}

impl MeshTextureRef {
    /// Rewrites the texture through `remap`, the texture id pool's
    /// relabeling from a [`MeshMain::gc`](crate::MeshMain::gc). Requires a
    /// live texture, so the translation resolves.
    pub(crate) fn relabel(&mut self, remap: &IdRemap<BMeshTexture, u32>) {
        self.texture_id = remap
            .new_id(self.texture_id)
            .expect("a texture reference draws a live texture in a valid state");
    }
}
