use crate::{Result, utilities::IdSelector};
use branded_id::U32Id;
use pathspec::{GitIgnoreRegex, is_file_match};
use voxcore::{BVoxClip, Error as VoxError, VoxExt, VoxMain};

/// Resolves clip selectors against `main` to the matching clip ids, in
/// document order and deduplicated. A glob in `select` matches clip names with
/// the gitignore engine. With neither selector every clip matches. Errors when
/// `select_index` holds an id `main` lacks.
pub fn select_clips<T: VoxExt>(
    main: &VoxMain<T>,
    select: &[String],
    select_index: &[IdSelector<BVoxClip>],
) -> Result<Vec<U32Id<BVoxClip>>> {
    for selector in select_index {
        if let Some(clip_id) = selector.first_missing(|id| main.clip(id).is_some()) {
            return Err(VoxError::UnknownClip { clip_id }.into());
        }
    }

    let all = select.is_empty() && select_index.is_empty();

    let patterns = GitIgnoreRegex::from_spans_ignore_inert(select)?;

    Ok(main
        .iter_clips()
        .filter(|(clip_id, clip)| {
            all || is_file_match(&patterns, &clip.name) == Some(true)
                || select_index
                    .iter()
                    .any(|selector| selector.contains(*clip_id))
        })
        .map(|(clip_id, _)| clip_id)
        .collect())
}

#[cfg(test)]
mod tests {
    use crate::utilities::{IdSelector, select_clips};
    use branded_id::U32Id;
    use voxcore::{BVoxClip, Error as VoxError, VoxClip, VoxMain};

    /// A main holding clips with `names`, in order.
    fn main_with_clips(names: &[&str]) -> VoxMain {
        let mut main = VoxMain::default();

        for name in names {
            main.retain_clip(VoxClip {
                name: name.to_string(),
                ..VoxClip::default()
            })
            .unwrap();
        }

        main
    }

    fn clip_id(index: u32) -> U32Id<BVoxClip> {
        U32Id::from_u32(index)
    }

    fn globs(patterns: &[&str]) -> Vec<String> {
        patterns.iter().map(|pattern| pattern.to_string()).collect()
    }

    #[test]
    fn no_selector_selects_every_clip() {
        let main = main_with_clips(&["walk", "run"]);

        assert_eq!(
            select_clips(&main, &[], &[]).unwrap(),
            [clip_id(0), clip_id(1)]
        );
    }

    #[test]
    fn globs_and_ids_union_in_document_order() {
        let main = main_with_clips(&["walk", "run", "walk-fast", "idle"]);

        let selected = select_clips(
            &main,
            &globs(&["walk*", "!walk-fast"]),
            &[IdSelector::id(clip_id(3))],
        )
        .unwrap();

        assert_eq!(selected, [clip_id(0), clip_id(3)]);
    }

    #[test]
    fn an_id_the_main_lacks_errors() {
        let main = main_with_clips(&["walk"]);

        assert_eq!(
            select_clips(&main, &[], &[IdSelector::id(clip_id(4))])
                .unwrap_err()
                .to_string(),
            VoxError::UnknownClip {
                clip_id: clip_id(4),
            }
            .to_string()
        );
    }
}
