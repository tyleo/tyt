use crate::{
    ProfilesConfig,
    commands::{SdfDocBuildConfig, SdfDocVoxelizeProfile},
};
use serde::Deserialize;

/// The `sdfDoc` section of a `.vxlconfig` layer, which holds an entry per
/// `sdf-doc` command that reads configuration.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SdfDocConfig {
    pub(crate) build: SdfDocBuildConfig,

    pub(crate) voxelize: ProfilesConfig<SdfDocVoxelizeProfile>,
}
