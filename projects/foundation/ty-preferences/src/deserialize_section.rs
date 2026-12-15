use serde::de::DeserializeOwned;
use serde_json::Value;
use std::io::{Error as IOError, ErrorKind, Result as IOResult};

/// The `key` section's `value` as a `T`. Errors with the path from `key` down
/// to the value that does not fit.
pub fn deserialize_section<T: DeserializeOwned>(value: &Value, key: &str) -> IOResult<T> {
    serde_path_to_error::deserialize(value).map_err(|error| {
        let path = error.path().to_string();

        let at = match (key, path.as_str()) {
            (key, ".") => key.to_owned(),
            ("", path) => path.to_owned(),
            (key, path) if path.starts_with('[') => format!("{key}{path}"),
            (key, path) => format!("{key}.{path}"),
        };

        let message = if at.is_empty() {
            error.inner().to_string()
        } else {
            format!("{at}: {}", error.inner())
        };

        IOError::new(ErrorKind::InvalidData, message)
    })
}

#[cfg(test)]
mod tests {
    use crate::deserialize_section;
    use serde::Deserialize;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[derive(Debug, Deserialize)]
    #[allow(dead_code)]
    struct Profile {
        width: u32,
    }

    #[test]
    fn an_error_reports_the_path_to_the_value_that_does_not_fit() {
        let value = json!({ "profiles": { "dusk": { "width": "wide" } } });

        let error =
            deserialize_section::<BTreeMap<String, BTreeMap<String, Profile>>>(&value, "object")
                .unwrap_err();

        assert_eq!(
            error.to_string(),
            "object.profiles.dusk.width: invalid type: string \"wide\", expected u32"
        );
    }
}
