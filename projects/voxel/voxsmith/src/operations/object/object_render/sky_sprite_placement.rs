use crate::operations::object::Rotation;
use branded_id::U32Id;
use voxrender::BRenderLight;

/// Where a sky sprite sits: where a directional light of its rotation
/// shines from, with the sprite's up along the rotation's +Y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkySpritePlacement {
    /// A rotation in the document's frame.
    Rotation {
        /// The rotation.
        rotation: Rotation,
    },

    /// The rotation of one of the run's directional lights, posed for each
    /// view.
    Light {
        /// The light.
        light_id: U32Id<BRenderLight>,
    },
}
