use sdfcore::SdfValue;
use voxcore::{VoxMap, VoxMapEntry, VoxValue};

/// A `json` value as voxcore holds it.
pub fn vox_value(value: &SdfValue) -> VoxValue {
    match value {
        SdfValue::Array(values) => VoxValue::Array(values.iter().map(vox_value).collect()),
        SdfValue::Bool(value) => VoxValue::Bool(*value),
        SdfValue::Null => VoxValue::Null,
        SdfValue::Number(value) => VoxValue::Number(*value),
        SdfValue::Object(map) => VoxValue::Object(VoxMap::new(
            map.entries()
                .iter()
                .map(|entry| VoxMapEntry {
                    key: entry.key.clone(),
                    value: vox_value(&entry.value),
                })
                .collect(),
        )),
        SdfValue::Text(value) => VoxValue::Text(value.clone()),
    }
}
