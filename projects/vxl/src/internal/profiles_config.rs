use serde::Deserialize;
use std::collections::BTreeMap;

/// A command's section of a `.vxlconfig` layer, which holds the command's
/// profiles by name.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ProfilesConfig<P> {
    pub(crate) profiles: BTreeMap<String, P>,
}
