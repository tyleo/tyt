use crate::MoveToScratchPrefs;
#[cfg(feature = "impl")]
use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf};

/// Preferences for `tyt-fs` loaded from the `fs` section of `.tytconfig`.
#[derive(Debug, Default)]
#[cfg_attr(
    feature = "impl",
    derive(Deserialize),
    serde(rename_all = "kebab-case", deny_unknown_fields)
)]
pub struct Prefs {
    /// Preferences for `move-to-scratch`, read from `fs.move-to-scratch`.
    #[cfg_attr(feature = "impl", serde(default))]
    pub move_to_scratch: MoveToScratchPrefs,

    /// Named base paths, keyed by name, read from the `fs.rel` section. Each
    /// value is interpreted relative to the config file that defines it.
    #[cfg_attr(feature = "impl", serde(default))]
    pub rel: HashMap<String, PathBuf>,
}
