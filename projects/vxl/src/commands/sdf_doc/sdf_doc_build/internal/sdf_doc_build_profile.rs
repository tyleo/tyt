use crate::{NamedCliValue, commands::SdfDocBuildFont};
use sdfj_builder::JavaScriptRuntime;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use ty_preferences::{Profile, ProfileDescription};

/// An `sdf-doc build` profile, whose elements each mirror a flag.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SdfDocBuildProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<ProfileDescription>,

    /// Mirrors `--font`.
    pub(crate) fonts: BTreeMap<String, SdfDocBuildFont>,

    /// Mirrors `--intern`.
    pub(crate) intern: Option<bool>,

    /// Mirrors `--library`.
    pub(crate) libraries: Vec<String>,

    /// Mirrors `--runtime`.
    pub(crate) runtime: Option<NamedCliValue<JavaScriptRuntime>>,

    /// Mirrors `--var`.
    pub(crate) vars: BTreeMap<String, Value>,

    /// Mirrors `--vars-from`.
    pub(crate) vars_from: Vec<String>,
}

impl Profile for SdfDocBuildProfile {
    fn description(&self) -> Option<&ProfileDescription> {
        self.description.as_ref()
    }
}
