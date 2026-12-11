use serde::Serialize;
use serde_json::Value;

/// One item a round's analyses recorded.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AnalysisItem {
    /// The prompt's number.
    pub num: u32,

    /// The run, 1 or 2, or `None` for an item about the prompt.
    pub run: Option<Value>,

    /// The analysis field the item sits in.
    pub field: &'static str,

    /// The item's text.
    pub text: Value,
}
