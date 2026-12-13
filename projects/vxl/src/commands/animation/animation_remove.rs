use crate::{
    Dependencies, EditDocument, Error, RequiredSelection, Result, flag_occurrences,
    parse_flag_index,
};
use clap::{ArgAction, Parser};
use voxcore::{BVoxClip, VoxTrackIndex};
use voxsmith::operations::animation::{remove_clip_tracks, remove_clips};

/// Removes clips, or with `--track`, tracks of the one selected clip.
#[derive(Clone, Debug, Parser)]
#[command(name = "remove")]
pub struct AnimationRemove {
    #[command(flatten)]
    document: EditDocument,

    #[command(flatten)]
    selection: RequiredSelection<BVoxClip>,

    /// Removes a track of the selected clip instead of the whole clip. Takes
    /// the track's kind, `rigid`, `flipbook`, or `palette`, and its index as
    /// `vxl animation show` prints it. Repeatable. Every index counts within
    /// the clip as it stood before the removal.
    #[arg(
        value_names = ["kind", "index"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    track: Vec<String>,
}

impl AnimationRemove {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let tracks = flag_occurrences::<2>(&self.track)
            .map(|[kind, index]| parse_track(kind, index))
            .collect::<Result<Vec<_>>>()?;

        self.document.edit(&dependencies, |main| {
            if tracks.is_empty() {
                let clip_ids = self.selection.resolve_clips(main)?;

                return Ok(remove_clips(main, &clip_ids)?);
            }

            let clip_id = self.selection.resolve_one_clip(main)?;

            Ok(remove_clip_tracks(main, clip_id, &tracks)?)
        })
    }
}

fn parse_track(kind: &str, index: &str) -> Result<VoxTrackIndex> {
    let index = parse_flag_index("--track", index)? as usize;

    match kind {
        "rigid" => Ok(VoxTrackIndex::Rigid(index)),

        "flipbook" => Ok(VoxTrackIndex::Flipbook(index)),

        "palette" => Ok(VoxTrackIndex::Palette(index)),

        _ => Err(Error::usage(format!(
            "--track takes a kind of `rigid`, `flipbook`, or `palette`, not `{kind}`"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use crate::commands::animation::animation_remove::parse_track;
    use voxcore::VoxTrackIndex;

    #[test]
    fn a_track_parses_its_kind_and_index() {
        assert_eq!(parse_track("rigid", "2").unwrap(), VoxTrackIndex::Rigid(2));
        assert_eq!(
            parse_track("palette", "0").unwrap(),
            VoxTrackIndex::Palette(0)
        );
    }

    #[test]
    fn a_bad_kind_or_index_errors() {
        let error = parse_track("bone", "0").unwrap_err().to_string();

        assert!(error.contains("not `bone`"), "{error}");
        assert!(parse_track("rigid", "-1").is_err());
    }
}
