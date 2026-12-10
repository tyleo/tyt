use crate::{Result, trial_error};
use serde_json::Value;

/// The field `key` of the object `value`, erroring when it is missing.
pub fn json_field<'a>(value: &'a Value, key: &str, context: &str) -> Result<&'a Value> {
    value
        .get(key)
        .ok_or_else(|| trial_error(format!("{context} holds no {key}")))
}
