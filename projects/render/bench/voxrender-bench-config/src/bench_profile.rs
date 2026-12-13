use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ty_preferences::ProfileDescription;

/// A named set of values for a bench app's options, as a `.voxbenchconfig`
/// holds it. Each key besides `description` and `basedOn` is an option's
/// long name in camelCase, such as `historyScale` for `--history-scale`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchProfile {
    /// What the profile is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<ProfileDescription>,

    /// The profiles whose values the profile starts from, each later one
    /// over the ones before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub based_on: Vec<String>,

    /// The options' values by the options' names, in the file's order.
    #[serde(flatten)]
    pub values: Map<String, Value>,
}
