use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// A finite `f64` greater than zero.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct PositiveF64(f64);

impl TryFrom<f64> for PositiveF64 {
    type Error = String;

    /// Accepts a finite number greater than zero.
    fn try_from(number: f64) -> Result<Self, Self::Error> {
        if !(number.is_finite() && number > 0.0) {
            return Err(format!("`{number}` must be greater than 0"));
        }

        Ok(PositiveF64(number))
    }
}

impl From<PositiveF64> for f64 {
    fn from(number: PositiveF64) -> Self {
        number.0
    }
}

impl FromStr for PositiveF64 {
    type Err = String;

    /// Parses a finite number greater than zero.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let number = (text.parse::<f64>()).map_err(|_| format!("`{text}` is not a number"))?;

        PositiveF64::try_from(number)
    }
}

#[cfg(test)]
mod tests {
    use crate::PositiveF64;

    #[test]
    fn a_number_over_zero_parses_and_the_rest_is_refused() {
        assert_eq!("0.25".parse(), PositiveF64::try_from(0.25));
        assert!("0".parse::<PositiveF64>().is_err());
        assert!("nan".parse::<PositiveF64>().is_err());
        assert!(serde_json::from_str::<PositiveF64>("-1").is_err());
    }
}
