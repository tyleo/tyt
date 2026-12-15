use crate::{BenchProfile, BenchStand};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What one `.voxbenchconfig` holds.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct BenchLayer {
    /// The profiles by name.
    pub profiles: BTreeMap<String, BenchProfile>,

    /// The stands `--place` takes by name.
    pub stands: BTreeMap<String, BenchStand>,
}
