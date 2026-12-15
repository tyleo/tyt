use serde::Deserialize;
use voxsmith::utilities::PartitionProperties;

/// A quantize partition list, where `*` stands for every property other than
/// the clustered one.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Vec<String>")]
pub struct PartitionEntry(pub(crate) PartitionProperties);

impl TryFrom<Vec<String>> for PartitionEntry {
    type Error = String;

    /// Accepts named partitions, or `*` alone.
    fn try_from(names: Vec<String>) -> Result<Self, Self::Error> {
        let named: Vec<_> = names.iter().filter(|name| *name != "*").cloned().collect();

        match named.len() < names.len() {
            true if !named.is_empty() => Err(
                "`*` covers every other property, so it takes no named partition beside it"
                    .to_owned(),
            ),

            true => Ok(PartitionEntry(PartitionProperties::All)),

            false => Ok(PartitionEntry(PartitionProperties::Named(named))),
        }
    }
}
