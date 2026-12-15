use serde::Deserialize;

/// A profile's `customs` key, carrying the leading underscore glTF requires of
/// an application-specific attribute.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(try_from = "String")]
pub struct CustomAttributeName(String);

impl CustomAttributeName {
    /// The attribute name, underscore included.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CustomAttributeName {
    type Error = String;

    /// Accepts a name with a leading underscore.
    fn try_from(name: String) -> Result<Self, Self::Error> {
        if !name.starts_with('_') {
            return Err(format!(
                "the customs key `{name}` lacks glTF's leading underscore, as `_{name}`"
            ));
        }

        Ok(CustomAttributeName(name))
    }
}
