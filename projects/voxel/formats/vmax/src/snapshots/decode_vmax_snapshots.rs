use crate::{
    VMaxSnapshot,
    snapshots::{CHUNK_PITCH, CHUNK_VOXELS, Error, Result, VMaxVoxel, decode_morton_3d},
};
use std::{array::from_fn, collections::BTreeMap};

/// Decodes voxel `snapshots` into model space, the inverse of
/// [`encode_vmax_snapshots`](crate::snapshots::encode_vmax_snapshots()).
/// Replays snapshots so the last snapshot of each chunk wins, and returns
/// voxels sorted by `(x, y, z)`.
pub fn decode_vmax_snapshots(snapshots: &[VMaxSnapshot]) -> Result<Vec<VMaxVoxel>> {
    let mut latest: BTreeMap<u32, &VMaxSnapshot> = BTreeMap::new();
    for snapshot in snapshots {
        latest.insert(snapshot.s.id.c, snapshot);
    }

    let mut voxels: BTreeMap<[i32; 3], VMaxVoxel> = BTreeMap::new();
    for (chunk_id, snapshot) in latest {
        let storage = &snapshot.s;
        let base = decode_morton_3d(chunk_id).map(|grid| grid as i32 * CHUNK_PITCH);
        // `st.min[3]` is the Morton code of the chunk's first `ds` slot.
        let morton_offset = match storage.st.min.get(3).map(|&offset| usize::try_from(offset)) {
            Some(Ok(offset)) => offset,

            _ => {
                return Err(Error::Invalid(format!(
                    "snapshot chunk {chunk_id} has invalid st.min {:?}; expected a 4-component Morton stat with a non-negative offset",
                    storage.st.min
                )));
            }
        };

        let (slots, remainder) = storage.ds.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(Error::Invalid(format!(
                "snapshot chunk {chunk_id} has {} data bytes, not whole two-byte voxels",
                storage.ds.len()
            )));
        }
        if CHUNK_VOXELS
            .checked_sub(morton_offset)
            .is_none_or(|room| slots.len() > room)
        {
            return Err(Error::Invalid(format!(
                "snapshot chunk {chunk_id} has {} voxels from Morton offset {morton_offset}, past the chunk's {CHUNK_VOXELS} slots",
                slots.len()
            )));
        }

        for (slot, &[material_idx, color_idx]) in slots.iter().enumerate() {
            if color_idx == 0 {
                continue;
            }
            let local = decode_morton_3d((morton_offset + slot) as u32);
            let position = from_fn(|axis| base[axis] + local[axis] as i32);
            voxels.insert(
                position,
                VMaxVoxel {
                    position,
                    material_idx,
                    color_idx,
                },
            );
        }
    }

    Ok(voxels.into_values().collect())
}

#[cfg(test)]
mod tests {
    use crate::snapshots::{VMaxVoxel, decode_vmax_snapshots, encode_vmax_snapshots};

    fn voxel(x: i32, y: i32, z: i32) -> VMaxVoxel {
        VMaxVoxel {
            position: [x, y, z],
            material_idx: 0,
            color_idx: 1,
        }
    }

    /// A snapshot whose `st.min` lacks its 4th (Morton-offset) component, or
    /// holds a negative one, can't place the chunk's voxels, so decoding
    /// rejects it instead of assuming or clamping to 0.
    #[test]
    fn rejects_a_missing_or_negative_morton_offset() {
        for min in [vec![0, 0, 0], vec![0, 0, 0, -1]] {
            let mut snapshots = encode_vmax_snapshots(&[voxel(1, 2, 3)]);
            snapshots[0].s.st.min = min;
            assert!(decode_vmax_snapshots(&snapshots).is_err());
        }
    }

    /// An odd-length `ds` ends in half a voxel, so it errors.
    #[test]
    fn rejects_an_odd_data_length() {
        let mut snapshots = encode_vmax_snapshots(&[voxel(1, 2, 3)]);
        snapshots[0].s.ds.push(0);

        let error = decode_vmax_snapshots(&snapshots).unwrap_err();

        assert!(error.to_string().contains("whole"), "{error}");
    }

    /// A `ds` running past the chunk's last slot would decode into the next
    /// chunk, so it errors.
    #[test]
    fn rejects_data_past_the_chunk() {
        let mut snapshots = encode_vmax_snapshots(&[voxel(1, 2, 3)]);
        let offset = snapshots[0].s.st.min[3] as usize;
        snapshots[0].s.ds.resize(2 * (32 * 32 * 32 - offset + 1), 0);

        let error = decode_vmax_snapshots(&snapshots).unwrap_err();

        assert!(error.to_string().contains("past"), "{error}");
    }

    /// A `ds` filling the chunk to its last slot decodes.
    #[test]
    fn decodes_data_ending_at_the_chunk_end() {
        let mut snapshots = encode_vmax_snapshots(&[voxel(1, 2, 3)]);
        let offset = snapshots[0].s.st.min[3] as usize;
        snapshots[0].s.ds.resize(2 * (32 * 32 * 32 - offset), 0);

        assert_eq!(decode_vmax_snapshots(&snapshots).unwrap(), [voxel(1, 2, 3)]);
    }
}
