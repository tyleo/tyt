use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// An `f64` over zero and at most one.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct PartF64(f64);

impl TryFrom<f64> for PartF64 {
    type Error = String;

    /// Accepts a number over zero and at most one.
    fn try_from(number: f64) -> Result<Self, Self::Error> {
        if !(number > 0.0 && number <= 1.0) {
            return Err(format!("`{number}` must be over 0 and at most 1"));
        }

        Ok(PartF64(number))
    }
}

impl From<PartF64> for f64 {
    fn from(part: PartF64) -> Self {
        part.0
    }
}

impl FromStr for PartF64 {
    type Err = String;

    /// Parses a number over zero and at most one.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let number = (text.parse::<f64>()).map_err(|_| format!("`{text}` is not a number"))?;

        PartF64::try_from(number)
    }
}

#[cfg(test)]
mod tests {
    use crate::PartF64;

    #[test]
    fn a_part_runs_over_zero_to_one() {
        assert_eq!("1".parse(), PartF64::try_from(1.0));
        assert!("0".parse::<PartF64>().is_err());
        assert!("1.1".parse::<PartF64>().is_err());
        assert!(serde_json::from_str::<PartF64>("-0.5").is_err());
    }
}
