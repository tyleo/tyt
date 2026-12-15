use crate::{CliValue, NamedCliValue};
use serde::Deserialize;
use voxsmith::operations::object::ArrayDomain;

/// A profile's `uvs` list, each domain listed once.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Vec<NamedCliValue<ArrayDomain>>")]
pub struct UvStreams(pub(crate) Vec<ArrayDomain>);

impl TryFrom<Vec<NamedCliValue<ArrayDomain>>> for UvStreams {
    type Error = String;

    /// Accepts domains in order, each once.
    fn try_from(domains: Vec<NamedCliValue<ArrayDomain>>) -> Result<Self, Self::Error> {
        let mut streams = Vec::new();

        for NamedCliValue(domain) in domains {
            if streams.contains(&domain) {
                return Err(format!("the list names `{}` twice", domain.name()));
            }

            streams.push(domain);
        }

        Ok(UvStreams(streams))
    }
}
