use crate::commands::{PaletteShowLayoutEntry, PropertySelectorEntry};
use serde::Deserialize;
use ty_preferences::{Description, Profile};

/// A `palette show` profile, each element mirroring a flag.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct PaletteShowProfile {
    /// Printed beside the profile name in the profile listings.
    pub(crate) description: Option<Description>,

    /// The profiles this profile builds on.
    pub(crate) based_on: Vec<String>,

    /// Mirrors `--properties-from` per entry. The layout never travels.
    pub(crate) properties_from: Vec<String>,

    /// Mirrors `--property` per entry.
    pub(crate) properties: Vec<PropertySelectorEntry>,

    /// Mirrors `--layout` with the display flags that layout takes.
    pub(crate) layout: Option<PaletteShowLayoutEntry>,
}

impl Profile for PaletteShowProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
    }

    fn imports(&self) -> Vec<(&'static str, &[String])> {
        vec![("propertiesFrom", &self.properties_from)]
    }
}
