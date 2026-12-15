use crate::{NamedCliValue, commands::SdfDocBuildFont};
use sdfj_builder::JavaScriptRuntime;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use ty_preferences::{Description, Profile};

/// An `sdf-doc build` profile, whose elements each mirror a flag. A key the
/// profile leaves out takes the flag's default.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SdfDocBuildProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// Mirrors `--font`.
    pub(crate) fonts: BTreeMap<String, SdfDocBuildFont>,

    /// Mirrors `--intern`.
    pub(crate) intern: bool,

    /// Mirrors `--library`.
    pub(crate) libraries: Vec<String>,

    /// Mirrors `--runtime`.
    pub(crate) runtime: NamedCliValue<JavaScriptRuntime>,

    /// Mirrors `--var`.
    pub(crate) vars: BTreeMap<String, Value>,

    /// Mirrors `--vars-from`.
    pub(crate) vars_from: Vec<String>,
}

impl Default for SdfDocBuildProfile {
    /// The flags' defaults.
    fn default() -> Self {
        SdfDocBuildProfile {
            description: None,
            fonts: BTreeMap::new(),
            intern: true,
            libraries: Vec::new(),
            runtime: NamedCliValue(JavaScriptRuntime::Node),
            vars: BTreeMap::new(),
            vars_from: Vec::new(),
        }
    }
}

impl Profile for SdfDocBuildProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }
}
