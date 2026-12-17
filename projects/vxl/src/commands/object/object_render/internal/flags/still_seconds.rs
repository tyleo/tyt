use serde::Deserialize;
use std::str::FromStr;

/// A still pose's time into its clip in seconds, finite and 0 or more.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "f64")]
pub struct StillSeconds(pub(crate) f64);

impl TryFrom<f64> for StillSeconds {
    type Error = String;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        if !(seconds.is_finite() && seconds >= 0.0) {
            return Err(format!(
                "a still pose takes a finite time of 0 seconds or more, not `{seconds}`"
            ));
        }

        Ok(StillSeconds(seconds))
    }
}

impl FromStr for StillSeconds {
    type Err = String;

    /// The error reports the text as given.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        (value.parse::<f64>().ok())
            .and_then(|seconds| StillSeconds::try_from(seconds).ok())
            .ok_or_else(|| {
                format!("a still pose takes a finite time of 0 seconds or more, not `{value}`")
            })
    }
}
