use serde::Deserialize;
use std::str::FromStr;

/// A perspective view's vertical field of view in degrees, greater than `0`
/// and less than `180`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "f64")]
pub struct FieldOfView(pub(crate) f64);

impl TryFrom<f64> for FieldOfView {
    type Error = String;

    /// Accepts a number greater than `0` and less than `180`.
    fn try_from(degrees: f64) -> Result<Self, Self::Error> {
        if !(degrees > 0.0 && degrees < 180.0) {
            return Err(format!(
                "`{degrees}` is not a field of view, which is greater than 0 and less than 180 \
                 degrees"
            ));
        }

        Ok(FieldOfView(degrees))
    }
}

impl FromStr for FieldOfView {
    type Err = String;

    /// Parses a number greater than `0` and less than `180`.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let degrees = value
            .parse::<f64>()
            .map_err(|_| format!("`{value}` is not a number"))?;

        FieldOfView::try_from(degrees)
    }
}
