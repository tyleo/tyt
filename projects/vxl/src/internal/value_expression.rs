use serde::Deserialize;
use vox_value_language::parse_expression;

/// A profile's value-language expression, checked to parse as one expression.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub struct ValueExpression(String);

impl ValueExpression {
    /// The expression text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ValueExpression {
    type Error = String;

    /// Accepts text that parses as one expression.
    fn try_from(text: String) -> Result<Self, Self::Error> {
        parse_expression(&text)
            .map_err(|error| format!("`{text}` does not parse as an expression: {error}"))?;

        Ok(ValueExpression(text))
    }
}
