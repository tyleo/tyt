use serde::{Deserialize, Serialize};

/// A description holding one line of text that is not blank.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(try_from = "String")]
pub struct Description(String);

impl Description {
    /// The description text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Description {
    type Error = String;

    /// Accepts one line holding more than whitespace.
    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.trim().is_empty() {
            return Err("a description must hold text".to_owned());
        }

        if text.contains(['\n', '\r']) {
            return Err(format!("the description {text:?} must be one line"));
        }

        Ok(Description(text))
    }
}

#[cfg(test)]
mod tests {
    use crate::Description;

    #[test]
    fn deserializes_one_line_of_text() {
        let description: Description = serde_json::from_str(r#""A base color texture""#).unwrap();

        assert_eq!(description.as_str(), "A base color texture");
    }

    #[test]
    fn rejects_an_empty_or_blank_description() {
        assert!(serde_json::from_str::<Description>(r#""""#).is_err());
        assert!(serde_json::from_str::<Description>(r#""  ""#).is_err());
    }

    #[test]
    fn rejects_a_line_break() {
        let error = serde_json::from_str::<Description>(r#""one\ntwo""#)
            .unwrap_err()
            .to_string();

        assert!(error.contains("must be one line"), "{error}");
        assert!(serde_json::from_str::<Description>(r#""one\rtwo""#).is_err());
    }
}
