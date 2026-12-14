use crate::SdfjMap;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One palette track value, in the form its property takes. Unlike
/// [`SdfjValue`](crate::SdfjValue), a number keeps its spelling, so an `int`
/// property rejects `1.0`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum SdfjPaletteTrackValue {
    /// A boolean.
    Bool(bool),

    /// A number spelled as an integer.
    Int(i64),

    /// A number spelled with a fraction or an exponent, or past the `i64`
    /// range.
    Float(#[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] f64),

    /// A string.
    Text(String),

    /// An ordered list of values.
    Array(Vec<SdfjPaletteTrackValue>),

    /// An ordered set of key/value pairs.
    Object(SdfjMap),

    /// JSON `null`.
    Null,
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjPaletteTrackValue;
    use serde_json::json;

    #[test]
    fn a_number_keeps_its_spelling() {
        let values: Vec<SdfjPaletteTrackValue> =
            serde_json::from_value(json!([1, 1.0, 1.5, -2])).unwrap();

        assert_eq!(
            values,
            [
                SdfjPaletteTrackValue::Int(1),
                SdfjPaletteTrackValue::Float(1.0),
                SdfjPaletteTrackValue::Float(1.5),
                SdfjPaletteTrackValue::Int(-2),
            ]
        );

        assert_eq!(serde_json::to_string(&values).unwrap(), "[1,1.0,1.5,-2]");
    }

    #[test]
    fn non_finite_numbers_error_on_write() {
        for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(serde_json::to_value(SdfjPaletteTrackValue::Float(number)).is_err());

            let tangent = SdfjPaletteTrackValue::Array(vec![SdfjPaletteTrackValue::Float(number)]);

            assert!(serde_json::to_value(tangent).is_err());
        }
    }
}
