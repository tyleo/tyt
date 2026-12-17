use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// A finite `f64` of zero or more.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct NonNegativeF64(f64);

impl TryFrom<f64> for NonNegativeF64 {
    type Error = String;

    /// Accepts a finite number of zero or more.
    fn try_from(number: f64) -> Result<Self, Self::Error> {
        if !(number.is_finite() && number >= 0.0) {
            return Err(format!("`{number}` must be 0 or more"));
        }

        Ok(NonNegativeF64(number))
    }
}

impl From<NonNegativeF64> for f64 {
    fn from(number: NonNegativeF64) -> Self {
        number.0
    }
}

impl FromStr for NonNegativeF64 {
    type Err = String;

    /// Parses a finite number of zero or more.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let number = (text.parse::<f64>()).map_err(|_| format!("`{text}` is not a number"))?;

        NonNegativeF64::try_from(number)
    }
}

#[cfg(test)]
mod tests {
    use crate::NonNegativeF64;

    #[test]
    fn zero_and_up_parse_and_the_rest_is_refused() {
        assert_eq!("0".parse(), NonNegativeF64::try_from(0.0));
        assert!("-1".parse::<NonNegativeF64>().is_err());
        assert!("inf".parse::<NonNegativeF64>().is_err());
        assert!(serde_json::from_str::<NonNegativeF64>("-0.5").is_err());
    }
}
