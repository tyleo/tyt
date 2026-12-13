use crate::Result;
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{BVoxClip, Error as VoxError, VoxExt, VoxMain};

/// Releases each clip in `clip_ids`. Errors, changing nothing, when an id is
/// not one of `main`'s clips.
pub fn remove_clips<T: VoxExt>(main: &mut VoxMain<T>, clip_ids: &[U32Id<BVoxClip>]) -> Result<()> {
    for &clip_id in clip_ids {
        if main.clip(clip_id).is_none() {
            return Err(VoxError::UnknownClip { clip_id }.into());
        }
    }

    let unique: HashSet<_> = clip_ids.iter().copied().collect();

    for clip_id in unique {
        main.release_clip(clip_id)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::animation::remove_clips, test_utilities::animated_main, utilities::select_clips,
    };
    use branded_id::U32Id;
    use voxcore::Error as VoxError;

    #[test]
    fn removes_the_selected_clips() {
        let mut main = animated_main();

        let clip_ids = select_clips(&main, &["wave".to_owned()], &[]).unwrap();

        remove_clips(&mut main, &[clip_ids[0], clip_ids[0]]).unwrap();

        let names: Vec<_> = main
            .iter_clips()
            .map(|(_, clip)| clip.name.as_str())
            .collect();

        assert_eq!(names, ["idle"]);
    }

    #[test]
    fn an_unknown_clip_errors_before_any_release() {
        let mut main = animated_main();

        let stray_id = U32Id::from_u32(7);

        let error = remove_clips(&mut main, &[U32Id::from_u32(0), stray_id]).unwrap_err();

        assert_eq!(
            error.to_string(),
            VoxError::UnknownClip { clip_id: stray_id }.to_string()
        );
        assert_eq!(main.clip_count(), 2);
    }
}
