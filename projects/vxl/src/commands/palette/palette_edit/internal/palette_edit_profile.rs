use serde::Deserialize;
use std::collections::BTreeMap;
use ty_preferences::{Profile, ProfileDescription};

/// A `palette edit` profile, each element mirroring a flag.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct PaletteEditProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<ProfileDescription>,

    /// Mirrors `--values-from` per entry. The properties never travel.
    pub(crate) values_from: Vec<String>,

    /// Mirrors `--value` per entry.
    pub(crate) values: Vec<String>,

    /// Mirrors `--write-property`, an expression per property.
    pub(crate) properties: BTreeMap<String, String>,
}

impl Profile for PaletteEditProfile {
    fn description(&self) -> Option<&ProfileDescription> {
        self.description.as_ref()
    }
}
