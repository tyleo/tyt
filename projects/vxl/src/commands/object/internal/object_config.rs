use crate::{
    ProfilesConfig,
    commands::{MeshProfile, ObjectVoxelsConfig, RenderProfile},
};
use serde::Deserialize;

/// The `object` section of a `.vxlconfig` layer, one entry per `object`
/// command that reads configuration.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ObjectConfig {
    pub(crate) mesh: ProfilesConfig<MeshProfile>,

    pub(crate) render: ProfilesConfig<RenderProfile>,

    pub(crate) voxels: ObjectVoxelsConfig,
}
