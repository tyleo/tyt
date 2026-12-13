use serde_json::Value;
use treegrid::number_json;
use voxcore::VoxValue;

/// A [`VoxValue`] from a `json` value pool as a [`serde_json::Value`].
pub fn vox_value_to_json(value: &VoxValue) -> Value {
    match value {
        VoxValue::Bool(boolean) => Value::Bool(*boolean),

        VoxValue::Number(number) => number_json(*number),

        VoxValue::Text(text) => Value::String(text.clone()),

        VoxValue::Null => Value::Null,

        VoxValue::Array(items) => Value::Array(items.iter().map(vox_value_to_json).collect()),

        VoxValue::Object(map) => Value::Object(
            map.entries()
                .iter()
                .map(|entry| (entry.key.clone(), vox_value_to_json(&entry.value)))
                .collect(),
        ),
    }
}
