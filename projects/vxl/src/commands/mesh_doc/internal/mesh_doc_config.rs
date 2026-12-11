use crate::{ProfilesConfig, commands::MeshDocVoxelizeProfile};
use serde::Deserialize;

/// The `meshDoc` section of a `.vxlconfig` layer, one entry per `mesh-doc`
/// command that reads configuration.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct MeshDocConfig {
    pub(crate) voxelize: ProfilesConfig<MeshDocVoxelizeProfile>,
}
