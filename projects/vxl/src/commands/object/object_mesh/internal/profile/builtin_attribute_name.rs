use serde::Deserialize;

/// A profile's `builtins` key: an attribute glTF defines, without the leading
/// underscore of a custom attribute.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(try_from = "String")]
pub struct BuiltinAttributeName(String);

impl BuiltinAttributeName {
    /// The attribute name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for BuiltinAttributeName {
    type Error = String;

    /// Accepts a name without a leading underscore.
    fn try_from(name: String) -> Result<Self, Self::Error> {
        if name.starts_with('_') {
            return Err(format!(
                "the builtins key `{name}` is custom, so it goes under customs"
            ));
        }

        Ok(BuiltinAttributeName(name))
    }
}
