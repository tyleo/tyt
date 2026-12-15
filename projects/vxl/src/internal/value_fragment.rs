use serde::Deserialize;
use vox_value_language::parse;

/// A profile's `values` entry, held as the program fragment it parses to with
/// its terminator appended.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub struct ValueFragment(String);

impl ValueFragment {
    /// The fragment, terminator included.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ValueFragment {
    type Error = String;

    /// Accepts bindings that parse once terminated.
    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.trim().is_empty() {
            return Err("the fragment holds only whitespace where bindings go".to_owned());
        }

        let fragment = format!("{text};");

        parse(&fragment).map_err(|error| format!("`{text}` does not parse: {error}"))?;

        Ok(ValueFragment(fragment))
    }
}
