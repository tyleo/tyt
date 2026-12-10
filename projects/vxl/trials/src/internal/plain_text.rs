use serde_json::Value;

/// `value` as plain text: a string as itself, and anything else as JSON.
pub fn plain_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),

        other => other.to_string(),
    }
}
