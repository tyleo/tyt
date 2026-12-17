use crate::{ValueExpression, ValueFragment};
use serde::Deserialize;
use std::collections::BTreeMap;
use ty_preferences::{Description, Profile};

/// A `palette edit` profile, each element mirroring a flag.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct PaletteEditProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--values-from` per entry. The properties never travel.
    pub(crate) values_from: Vec<String>,

    /// Mirrors `--value` per entry.
    pub(crate) values: Vec<ValueFragment>,

    /// Mirrors `--write-property`, an expression per property.
    pub(crate) properties: BTreeMap<String, ValueExpression>,
}

impl Profile for PaletteEditProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
    }

    fn imports(&self) -> Vec<(&'static str, &[String])> {
        vec![("valuesFrom", &self.values_from)]
    }
}
