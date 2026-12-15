use serde::{Deserialize, Deserializer, de::Error as DeError};

/// A profile list holding at least one item. An empty list errors, because
/// an element the profile leaves unset omits its key.
pub fn deserialize_non_empty<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let items = Vec::<T>::deserialize(deserializer)?;

    if items.is_empty() {
        return Err(D::Error::custom(
            "the list is empty, and an element the profile leaves unset omits its key",
        ));
    }

    Ok(items)
}
