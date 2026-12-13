use crate::{Error, Result};
use branded_id::U32Id;
use std::{cmp::Reverse, collections::HashSet};
use voxcore::{BVoxClip, Error as VoxError, VoxExt, VoxMain, VoxTrackIndex};

/// Releases each of `tracks` from clip `clip_id`. Each index counts within the
/// clip as it stood before the removal. Errors, changing nothing, when
/// `clip_id` is not one of `main`'s clips, a track is not one of the clip's, or
/// a track repeats.
pub fn remove_clip_tracks<T: VoxExt>(
    main: &mut VoxMain<T>,
    clip_id: U32Id<BVoxClip>,
    tracks: &[VoxTrackIndex],
) -> Result<()> {
    let Some(clip) = main.clip(clip_id) else {
        return Err(VoxError::UnknownClip { clip_id }.into());
    };

    let mut seen = HashSet::new();

    for &track in tracks {
        let count = match track {
            VoxTrackIndex::Rigid(_) => clip.rigid_tracks.len(),
            VoxTrackIndex::Flipbook(_) => clip.flipbook_tracks.len(),
            VoxTrackIndex::Palette(_) => clip.palette_tracks.len(),
        };

        if index(track) >= count {
            return Err(VoxError::UnknownTrack { clip_id, track }.into());
        }

        if !seen.insert(track) {
            return Err(Error::invalid(format!("{track} is named twice")));
        }
    }

    // Releasing the highest index first keeps every lower index in place.
    let mut ordered = tracks.to_vec();

    ordered.sort_by_key(|&track| Reverse(index(track)));

    for track in ordered {
        main.release_clip_track(clip_id, track)?;
    }

    Ok(())
}

fn index(track: VoxTrackIndex) -> usize {
    match track {
        VoxTrackIndex::Rigid(index)
        | VoxTrackIndex::Flipbook(index)
        | VoxTrackIndex::Palette(index) => index,
    }
}

#[cfg(test)]
mod tests {
    use crate::{operations::animation::remove_clip_tracks, test_utilities::animated_main};
    use branded_id::U32Id;
    use voxcore::{Error as VoxError, VoxRigidTrackValues, VoxTrackIndex};

    #[test]
    fn indices_count_within_the_clip_before_the_removal() {
        let mut main = animated_main();

        let clip_id = U32Id::from_u32(0);

        let tracks = [
            VoxTrackIndex::Rigid(0),
            VoxTrackIndex::Palette(0),
            VoxTrackIndex::Rigid(1),
        ];

        remove_clip_tracks(&mut main, clip_id, &tracks[..2]).unwrap();

        let clip = main.clip(clip_id).unwrap();

        assert_eq!(clip.rigid_tracks.len(), 1);
        assert!(matches!(
            clip.rigid_tracks[0].values,
            VoxRigidTrackValues::Position(_)
        ));
        assert_eq!(clip.flipbook_tracks.len(), 1);
        assert!(clip.palette_tracks.is_empty());

        let mut main = animated_main();

        remove_clip_tracks(&mut main, clip_id, &[tracks[0], tracks[2]]).unwrap();

        assert!(main.clip(clip_id).unwrap().rigid_tracks.is_empty());
    }

    #[test]
    fn a_missing_or_repeated_track_errors_before_any_release() {
        let mut main = animated_main();

        let clip_id = U32Id::from_u32(0);

        let before = main.clip(clip_id).unwrap().clone();

        let missing = VoxTrackIndex::Flipbook(1);

        let error = remove_clip_tracks(&mut main, clip_id, &[VoxTrackIndex::Rigid(0), missing])
            .unwrap_err();

        assert_eq!(
            error.to_string(),
            VoxError::UnknownTrack {
                clip_id,
                track: missing,
            }
            .to_string()
        );

        let repeated = [VoxTrackIndex::Rigid(1), VoxTrackIndex::Rigid(1)];

        let error = remove_clip_tracks(&mut main, clip_id, &repeated).unwrap_err();

        assert_eq!(error.to_string(), "rigid track 1 is named twice");
        assert_eq!(main.clip(clip_id), Some(&before));
    }
}
