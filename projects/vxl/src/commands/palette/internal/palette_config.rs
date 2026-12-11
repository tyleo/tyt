use crate::{
    ProfilesConfig, QuantizeProfile,
    commands::{PaletteEditProfile, PaletteShowProfile},
};
use serde::Deserialize;

/// The `palette` section of a `.vxlconfig` layer, one entry per `palette`
/// command that reads configuration.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PaletteConfig {
    pub(crate) edit: ProfilesConfig<PaletteEditProfile>,

    pub(crate) quantize: ProfilesConfig<QuantizeProfile>,

    pub(crate) show: ProfilesConfig<PaletteShowProfile>,
}
