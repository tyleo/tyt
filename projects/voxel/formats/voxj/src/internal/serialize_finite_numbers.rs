use serde::{Serializer, ser::Error as SerError};

/// Serializes `numbers`. A NaN or an infinity errors because serde_json would
/// write either as `null`.
pub fn serialize_finite_numbers<S>(numbers: &[f64], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    if let Some(number) = numbers.iter().find(|number| !number.is_finite()) {
        return Err(SerError::custom(format!(
            "track number must be finite, not {number}"
        )));
    }

    serializer.collect_seq(numbers)
}
