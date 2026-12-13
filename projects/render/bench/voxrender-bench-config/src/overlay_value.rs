use crate::ProfileValue;

/// Sets `value` into `values` over the value at its key and over any value
/// whose key `excludes` says excludes it.
pub fn overlay_value(
    values: &mut Vec<ProfileValue>,
    value: ProfileValue,
    excludes: &dyn Fn(&str, &str) -> bool,
) {
    match values.iter_mut().find(|set| set.key == value.key) {
        Some(set) => *set = value,

        None => {
            values.retain(|set| !excludes(&set.key, &value.key));
            values.push(value);
        }
    }
}
