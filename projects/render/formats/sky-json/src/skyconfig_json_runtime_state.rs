use crate::{
    SkyconfigJsonBase, SkyconfigJsonLayer, SkyconfigJsonNames, SkyconfigJsonSky,
    SkyconfigJsonSprite,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The skies of a Sky Config Json document and the tables they draw from,
/// each entry referenced by its index in its table.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyconfigJsonRuntimeState {
    /// The skies' backgrounds.
    pub bases: Vec<SkyconfigJsonBase>,

    /// The layers skies draw over their bases.
    pub layers: Vec<SkyconfigJsonLayer>,

    /// The sprites skies lay over their bases and layers.
    pub sprites: Vec<SkyconfigJsonSprite>,

    /// The skies.
    pub skies: Vec<SkyconfigJsonSky>,

    /// The names a bake reads skies by and writes sprites under.
    pub names: SkyconfigJsonNames,
}
