use crate::{NamedCliValue, PositiveF64};
use serde::Deserialize;
use std::num::NonZeroU32;
use voxsmith::utilities::{GridResolution, ResolutionReference};

/// A profile's grid resolution. Its `kind` picks the flag it mirrors.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ResolutionEntry {
    /// Mirrors `--resolution`.
    ReferenceCount {
        reference: NamedCliValue<ResolutionReference>,

        count: NonZeroU32,
    },

    /// Mirrors `--voxel-size`.
    VoxelSize { size: PositiveF64 },
}

impl From<ResolutionEntry> for GridResolution {
    fn from(entry: ResolutionEntry) -> Self {
        match entry {
            ResolutionEntry::ReferenceCount { reference, count } => {
                GridResolution::ReferenceCount {
                    reference: reference.0,
                    count,
                }
            }

            ResolutionEntry::VoxelSize { size } => GridResolution::VoxelSize(size.0),
        }
    }
}
