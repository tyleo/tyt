use crate::PositiveF64;
use serde::Deserialize;
use voxsmith::operations::object::FitOrFixed;

/// A profile's length the `fit` rule can set, `fit` or meters: an orbit's
/// distance or an orthographic projection's scale.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "FitOrFixedRepr")]
pub struct FitOrFixedEntry(pub(crate) FitOrFixed);

impl Default for FitOrFixedEntry {
    /// `fit`, the length of an orbit or an orthographic projection that sets
    /// none.
    fn default() -> Self {
        FitOrFixedEntry(FitOrFixed::Fit)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum FitOrFixedRepr {
    Keyword(String),

    Meters(f64),
}

impl TryFrom<FitOrFixedRepr> for FitOrFixedEntry {
    type Error = String;

    fn try_from(repr: FitOrFixedRepr) -> Result<Self, String> {
        match repr {
            FitOrFixedRepr::Keyword(keyword) if keyword == "fit" => {
                Ok(FitOrFixedEntry(FitOrFixed::Fit))
            }

            FitOrFixedRepr::Keyword(keyword) => {
                Err(format!("`{keyword}` is not a length; use fit or meters"))
            }

            FitOrFixedRepr::Meters(meters) => Ok(FitOrFixedEntry(FitOrFixed::Fixed(
                PositiveF64::try_from(meters)?.0,
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::commands::FitOrFixedEntry;
    use voxsmith::operations::object::FitOrFixed;

    #[test]
    fn fit_or_a_positive_number() {
        assert_eq!(
            serde_json::from_str::<FitOrFixedEntry>(r#""fit""#).unwrap(),
            FitOrFixedEntry(FitOrFixed::Fit)
        );
        assert_eq!(
            serde_json::from_str::<FitOrFixedEntry>("2.5").unwrap(),
            FitOrFixedEntry(FitOrFixed::Fixed(2.5))
        );
        assert!(serde_json::from_str::<FitOrFixedEntry>("0").is_err());
        assert!(serde_json::from_str::<FitOrFixedEntry>(r#""near""#).is_err());
    }
}
