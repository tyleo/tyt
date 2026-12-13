use crate::VoxjMap;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize, Serializer, ser::Error as SerError};

/// One palette track value, in the shape of its property's value pool kind.
/// Unlike [`VoxjValue`](crate::VoxjValue), a number keeps its spelling, so an
/// `int` property rejects `1.0`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum VoxjPaletteTrackValue {
    /// A boolean.
    Bool(bool),

    /// A number spelled as an integer.
    Int(i64),

    /// A number spelled with a fraction or an exponent, or past the `i64`
    /// range.
    Float(f64),

    /// A string.
    Text(String),

    /// An ordered list of values.
    Array(Vec<VoxjPaletteTrackValue>),

    /// An ordered set of key/value pairs.
    Object(VoxjMap),

    /// JSON `null`.
    Null,
}

#[cfg(feature = "serde")]
impl Serialize for VoxjPaletteTrackValue {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            VoxjPaletteTrackValue::Bool(flag) => serializer.serialize_bool(*flag),

            VoxjPaletteTrackValue::Int(number) => serializer.serialize_i64(*number),

            // serde_json writes a non-finite number as `null`.
            VoxjPaletteTrackValue::Float(number) if !number.is_finite() => Err(SerError::custom(
                format!("palette track number must be finite, not {number}"),
            )),

            VoxjPaletteTrackValue::Float(number) => serializer.serialize_f64(*number),

            VoxjPaletteTrackValue::Text(text) => serializer.serialize_str(text),

            VoxjPaletteTrackValue::Array(items) => items.serialize(serializer),

            VoxjPaletteTrackValue::Object(object) => object.serialize(serializer),

            VoxjPaletteTrackValue::Null => serializer.serialize_unit(),
        }
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::VoxjPaletteTrackValue;
    use serde_json::json;

    #[test]
    fn a_number_keeps_its_spelling() {
        let values: Vec<VoxjPaletteTrackValue> =
            serde_json::from_value(json!([1, 1.0, 1.5, -2])).unwrap();

        assert_eq!(
            values,
            [
                VoxjPaletteTrackValue::Int(1),
                VoxjPaletteTrackValue::Float(1.0),
                VoxjPaletteTrackValue::Float(1.5),
                VoxjPaletteTrackValue::Int(-2),
            ]
        );

        assert_eq!(serde_json::to_string(&values).unwrap(), "[1,1.0,1.5,-2]");
    }

    #[test]
    fn non_finite_numbers_error_on_write() {
        for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(serde_json::to_value(VoxjPaletteTrackValue::Float(number)).is_err());
        }
    }
}
