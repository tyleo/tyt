#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The colors a sky's faces take. `kind` selects how they're picked.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SkyconfigJsonPalette {
    /// Colors fit to the sky in OKLab around the stars' and the clouds'
    /// tones.
    Fit {
        /// How many colors, the tones included. The fit adds at least four.
        count: u32,
    },

    /// Colors given as `#RRGGBB`.
    Fixed {
        /// The colors.
        colors: Vec<String>,
    },
}
