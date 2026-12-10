use serde_json::Value;

/// The items of an analysis field: a list's entries, or a lone value that
/// reads as more than blank.
pub fn analysis_entries(value: &Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items.clone(),

        Value::Null | Value::Bool(false) => Vec::new(),

        Value::String(text) if text.trim().is_empty() => Vec::new(),

        other => vec![other.clone()],
    }
}

#[cfg(test)]
mod tests {
    use crate::analysis_entries;
    use serde_json::json;

    #[test]
    fn blank_text_holds_no_item_and_a_list_holds_its_entries() {
        assert_eq!(analysis_entries(&json!(["a", "b"])).len(), 2);
        assert!(analysis_entries(&json!("  ")).is_empty());
        assert!(analysis_entries(&json!(null)).is_empty());
        assert_eq!(analysis_entries(&json!("none")), vec![json!("none")]);
    }
}
