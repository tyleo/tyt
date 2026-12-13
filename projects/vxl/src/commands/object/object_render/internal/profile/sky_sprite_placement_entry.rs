use crate::commands::RotationEntry;
use branded_id::U32Id;
use serde::Deserialize;
use voxsmith::operations::object::SkySpritePlacement;

/// Where a profile's sky sprite sits: where a directional light of its
/// rotation shines from.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum SkySpritePlacementEntry {
    /// A rotation in the world frame.
    Rotation { rotation: RotationEntry },

    /// The rig's directional light at `index`, its list position.
    Light { index: u32 },
}

impl SkySpritePlacementEntry {
    /// The placement in voxsmith's shape.
    pub(crate) fn to_placement(self) -> SkySpritePlacement {
        match self {
            SkySpritePlacementEntry::Rotation { rotation } => SkySpritePlacement::Rotation {
                rotation: rotation.to_rotation(),
            },

            SkySpritePlacementEntry::Light { index } => SkySpritePlacement::Light {
                light_id: U32Id::from_u32(index),
            },
        }
    }
}
