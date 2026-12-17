use crate::{NamedCliValue, commands::SdfDocBuildFont};
use sdfj_builder::JavaScriptRuntime;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use ty_preferences::{Description, Profile};

/// An `sdf-doc build` profile, whose elements each mirror a flag. A key the
/// profile and its bases leave out takes the flag's default.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SdfDocBuildProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--font`.
    pub(crate) fonts: BTreeMap<String, SdfDocBuildFont>,

    /// Mirrors `--intern`.
    pub(crate) intern: Option<bool>,

    /// Mirrors `--library`.
    pub(crate) libraries: Option<Vec<String>>,

    /// Mirrors `--runtime`.
    pub(crate) runtime: Option<NamedCliValue<JavaScriptRuntime>>,

    /// Mirrors `--var`.
    pub(crate) vars: BTreeMap<String, Value>,

    /// Mirrors `--vars-from`.
    pub(crate) vars_from: Vec<String>,
}

impl Profile for SdfDocBuildProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
    }

    fn imports(&self) -> Vec<(&'static str, &[String])> {
        vec![("varsFrom", &self.vars_from)]
    }
}
