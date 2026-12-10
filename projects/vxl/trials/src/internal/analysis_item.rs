use serde_json::{Map, Value};

/// One item a round's analyses recorded.
#[derive(Clone, Debug, PartialEq)]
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

impl AnalysisItem {
    /// The item as the gallery's findings list it.
    pub fn to_json(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("num".into(), self.num.into());
        fields.insert("run".into(), self.run.clone().unwrap_or(Value::Null));
        fields.insert("field".into(), self.field.into());
        fields.insert("text".into(), self.text.clone());

        Value::Object(fields)
    }
}

#[cfg(test)]
mod tests {
    use crate::AnalysisItem;
    use serde_json::json;

    #[test]
    fn an_item_lists_as_the_gallery_reads_it() {
        let item = AnalysisItem {
            num: 3,
            run: None,
            field: "comparison",
            text: json!("x"),
        };

        assert_eq!(
            item.to_json(),
            json!({"num": 3, "run": null, "field": "comparison", "text": "x"})
        );
    }
}
