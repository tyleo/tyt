use crate::{Error, Result, parse_id_selector};
use branded_id::U32Id;
use clap::Args;
use voxcore::{BVoxClip, VoxExt, VoxMain};
use voxsmith::utilities::{IdSelector, select_clips};

/// Optional clip selectors. With none given, a command reads every clip.
#[derive(Clone, Debug, Args)]
pub struct ClipSelection {
    /// Chooses clips by gitignore-style pattern matched against clip names.
    /// Repeatable; unions with `--select-index`.
    #[arg(value_name = "select", long)]
    select: Vec<String>,

    /// Chooses clips by id: an integer, an inclusive `a-b` range, or `*` for
    /// every clip. Repeatable; unions with `--select`.
    #[arg(value_name = "select-index", long, value_parser = parse_id_selector::<BVoxClip>)]
    select_index: Vec<IdSelector<BVoxClip>>,
}

impl ClipSelection {
    /// The ids of the clips the selectors match in `main`, in document order.
    /// Errors on an id `main` lacks. Gives a usage error when the given
    /// selectors match nothing.
    pub fn resolve<T: VoxExt>(&self, main: &VoxMain<T>) -> Result<Vec<U32Id<BVoxClip>>> {
        let clip_ids = select_clips(main, &self.select, &self.select_index)?;

        let has_selectors = !self.select.is_empty() || !self.select_index.is_empty();

        if has_selectors && clip_ids.is_empty() {
            return Err(Error::usage(
                "no clip matched the selection; check --select and --select-index",
            ));
        }

        Ok(clip_ids)
    }
}

#[cfg(test)]
mod tests {
    use crate::{commands::ClipSelection, try_parse_args};
    use voxcore::{VoxClip, VoxMain};

    #[test]
    fn a_selector_matching_nothing_is_an_error_but_no_selector_is_not() {
        let mut main: VoxMain = VoxMain::default();

        let clip = VoxClip {
            name: "walk".to_owned(),
            ..VoxClip::default()
        };

        main.retain_clip(clip).unwrap();

        let resolve = |args: &[&str]| {
            try_parse_args::<ClipSelection>(args)
                .unwrap()
                .resolve(&main)
        };

        assert!(resolve(&["--select", "run"]).is_err());
        assert!(resolve(&["--select-index", "3"]).is_err());
        assert_eq!(resolve(&[]).unwrap().len(), 1);
        assert_eq!(resolve(&["--select", "w*"]).unwrap().len(), 1);
    }
}
