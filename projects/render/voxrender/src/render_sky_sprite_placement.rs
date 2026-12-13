use crate::BRenderLight;
use branded_id::U32Id;
use ty_math::TyQuaternionF64;

/// Where a sky sprite sits: along its rotation's +Z, with its image's up
/// along the rotation's +Y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderSkySpritePlacement {
    /// The sprite's own rotation.
    Rotation {
        /// The rotation, a unit quaternion.
        rotation: TyQuaternionF64,
    },

    /// The rotation of a directional light of the scene. The light shines
    /// down its -Z, which puts the sprite where the light comes from.
    Light {
        /// The light.
        light_id: U32Id<BRenderLight>,
    },
}
