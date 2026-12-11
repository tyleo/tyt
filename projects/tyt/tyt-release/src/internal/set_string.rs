use toml_edit::Value;

/// Sets `value` to the string `text`, keeping its surrounding whitespace and
/// comments.
pub fn set_string(value: &mut Value, text: &str) {
    let decor = value.decor().clone();
    *value = Value::from(text);
    *value.decor_mut() = decor;
}
