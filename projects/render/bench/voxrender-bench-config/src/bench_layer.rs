use crate::BenchProfile;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What one `.voxbenchconfig` holds.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct BenchLayer {
    /// The profiles by name.
    pub profiles: BTreeMap<String, BenchProfile>,

    /// Stand pins by name, each as text `--place` takes in the name's place.
    pub stands: BTreeMap<String, String>,
}
