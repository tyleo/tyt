use crate::ProfileSet;
use serde::de::DeserializeOwned;

/// A set holding the built-in profiles `entries`, each a name with its JSON.
pub fn profile_set_from_json<P: DeserializeOwned>(entries: &[(&str, &str)]) -> ProfileSet<P> {
    ProfileSet::layered(
        (entries.iter())
            .map(|(name, json)| ((*name).to_owned(), serde_json::from_str(json).unwrap()))
            .collect(),
        [],
    )
}
