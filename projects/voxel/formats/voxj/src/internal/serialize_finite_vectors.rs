use serde::{
    Serialize, Serializer,
    ser::{Error as SerError, SerializeTuple},
};

/// Serializes `vectors`. A NaN or an infinity errors because serde_json would
/// write either as `null`.
pub fn serialize_finite_vectors<S, const N: usize>(
    vectors: &[[f64; N]],
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    if let Some(component) = vectors
        .iter()
        .flatten()
        .find(|component| !component.is_finite())
    {
        return Err(SerError::custom(format!(
            "track component must be finite, not {component}"
        )));
    }

    serializer.collect_seq(vectors.iter().map(Components))
}

/// serde implements `Serialize` for arrays one length at a time, so a generic
/// `N` needs this wrapper.
struct Components<'a, const N: usize>(&'a [f64; N]);

impl<const N: usize> Serialize for Components<'_, N> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tuple = serializer.serialize_tuple(N)?;

        for component in self.0 {
            tuple.serialize_element(component)?;
        }

        tuple.end()
    }
}
