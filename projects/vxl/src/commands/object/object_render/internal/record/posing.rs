use crate::{Error, Result};
use branded_id::U32Id;
use std::num::NonZeroU32;
use voxcore::{BVoxClip, VoxClipPose, VoxExt, VoxMain};
use voxsmith::Error as VoxsmithError;

/// How a run poses the model.
#[derive(Clone, Debug, PartialEq)]
pub enum Posing {
    /// The model at rest.
    Rest,

    /// The clip `clip` at `time` seconds.
    Still { clip: String, time: f64 },

    /// `frames` times of the clip `clip`, 2 or more, spread evenly from its
    /// start to its end.
    Filmstrip { clip: String, frames: NonZeroU32 },

    /// The clip `clip` played once at `fps` frames per second, frame `i` at
    /// `i / fps` seconds through the last at or before its end.
    Video { clip: String, fps: NonZeroU32 },
}

impl Posing {
    /// The poses the run draws in time order, or `None` at rest. Errors when
    /// two of `main`'s clips share a name or none has the run's, a still's
    /// time is past the clip's end, a filmstrip's clip ends at its start, or a
    /// video's clip ends before its second frame.
    pub(crate) fn poses<T: VoxExt>(&self, main: &VoxMain<T>) -> Result<Option<Vec<VoxClipPose>>> {
        match self {
            Posing::Rest => Ok(None),

            Posing::Still { clip, time } => {
                let (clip_id, end) = find_clip(main, "--clip", clip)?;

                if *time > end {
                    return Err(Error::usage(format!(
                        "--clip poses `{clip}` at {time} seconds, past its end at {end}"
                    )));
                }

                Ok(Some(vec![sample(main, clip_id, *time)?]))
            }

            Posing::Filmstrip { clip, frames } => {
                let (clip_id, end) = find_clip(main, "--filmstrip", clip)?;

                if end == 0.0 {
                    return Err(Error::usage(format!(
                        "--filmstrip spreads its frames over `{clip}`, which ends at its start; \
                         give --clip {clip} 0"
                    )));
                }

                let last = f64::from(frames.get() - 1);

                let poses = (0..frames.get())
                    .map(|frame| sample(main, clip_id, end * (f64::from(frame) / last)))
                    .collect::<Result<_>>()?;

                Ok(Some(poses))
            }

            Posing::Video { clip, fps } => {
                let (clip_id, end) = find_clip(main, "--video", clip)?;

                if end == 0.0 {
                    return Err(Error::usage(format!(
                        "--video plays `{clip}`, which ends at its start; give --clip {clip} 0"
                    )));
                }

                let rate = f64::from(fps.get());

                let times: Vec<f64> = (0..=u32::MAX)
                    .map(|frame| f64::from(frame) / rate)
                    .take_while(|&time| time <= end)
                    .collect();

                if times.len() < 2 {
                    return Err(Error::usage(format!(
                        "--video plays `{clip}` at {fps} frames per second, and its end at {end} \
                         seconds comes before the second frame; give more frames per second"
                    )));
                }

                let poses = times
                    .into_iter()
                    .map(|time| sample(main, clip_id, time))
                    .collect::<Result<_>>()?;

                Ok(Some(poses))
            }
        }
    }

    /// What the file stem gains after a hyphen: the clip's name, then a
    /// still's time. `None` at rest.
    pub(crate) fn stem_suffix(&self) -> Option<String> {
        match self {
            Posing::Rest => None,

            Posing::Still { clip, time } => Some(format!("{clip}-{time}")),

            Posing::Filmstrip { clip, .. } | Posing::Video { clip, .. } => Some(clip.clone()),
        }
    }
}

/// The clip `name` of `main` for `flag`, beside the time it ends at. Errors
/// when two of `main`'s clips share a name or none has `name`.
fn find_clip<T: VoxExt>(
    main: &VoxMain<T>,
    flag: &str,
    name: &str,
) -> Result<(U32Id<BVoxClip>, f64)> {
    let clip_ids = main.clip_ids_by_name().map_err(VoxsmithError::from)?;

    if let Some(&clip_id) = clip_ids.get(name) {
        let clip = main
            .clip(clip_id)
            .expect("a named clip is one of the main's");

        return Ok((clip_id, clip.duration()));
    }

    let names: Vec<_> = main
        .iter_clips()
        .map(|(_, clip)| format!("`{}`", clip.name))
        .collect();

    Err(Error::usage(if names.is_empty() {
        format!("{flag} poses the clip `{name}`, and the document holds no clip")
    } else {
        format!(
            "{flag} poses the clip `{name}`, and the document's clips are {}",
            names.join(", ")
        )
    }))
}

/// The pose of clip `clip_id` at `time` seconds.
fn sample<T: VoxExt>(
    main: &VoxMain<T>,
    clip_id: U32Id<BVoxClip>,
    time: f64,
) -> Result<VoxClipPose> {
    Ok(main
        .sample_clip(clip_id, time)
        .map_err(VoxsmithError::from)?)
}

#[cfg(test)]
mod tests {
    use crate::commands::Posing;
    use std::num::NonZeroU32;
    use ty_math::TyVector3U32;
    use voxcore::{
        VoxClip, VoxFlipbookTrack, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain, VoxObject,
    };

    /// A flipbook of two frames under clips that key `times` to `frames`,
    /// one clip per `(name, times, frames)` entry.
    fn flipbook(clips: &[(&str, &[f64], &[usize])]) -> VoxMain {
        let mut main = VoxMain::default();

        let frame_ids = ["a", "b"].map(|name| {
            main.retain_object(VoxObject::new(name.to_owned(), TyVector3U32::ONE).unwrap())
                .unwrap()
        });

        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                name: "flame".to_owned(),
                kind: VoxHierarchyNodeKind::Flipbook {
                    rest_frame: 0,
                    frame_ids: frame_ids.to_vec(),
                },
                ..Default::default()
            })
            .unwrap();

        for (name, times, frames) in clips {
            main.retain_clip(VoxClip {
                name: (*name).to_owned(),
                flipbook_tracks: vec![VoxFlipbookTrack {
                    node_id,
                    times: times.to_vec(),
                    frames: frames.to_vec(),
                }],
                ..VoxClip::default()
            })
            .unwrap();
        }

        main
    }

    /// The frame each pose `posing` draws of `main` shows.
    fn shown(posing: &Posing, main: &VoxMain) -> Vec<usize> {
        posing
            .poses(main)
            .unwrap()
            .unwrap()
            .iter()
            .map(|pose| pose.flipbook_frames[0].frame)
            .collect()
    }

    /// A filmstrip of `frames` frames over `flicker`.
    fn filmstrip(frames: u32) -> Posing {
        Posing::Filmstrip {
            clip: "flicker".to_owned(),
            frames: NonZeroU32::new(frames).unwrap(),
        }
    }

    /// A video of `flicker` at `fps` frames per second.
    fn video(fps: u32) -> Posing {
        Posing::Video {
            clip: "flicker".to_owned(),
            fps: NonZeroU32::new(fps).unwrap(),
        }
    }

    /// A still of `flicker` at `time` seconds.
    fn still(time: f64) -> Posing {
        Posing::Still {
            clip: "flicker".to_owned(),
            time,
        }
    }

    #[test]
    fn a_filmstrip_spreads_its_frames_from_the_start_to_the_end() {
        let main = flipbook(&[("flicker", &[0.0, 1.0, 2.0], &[0, 1, 0])]);

        assert_eq!(shown(&filmstrip(3), &main), [0, 1, 0]);
        assert_eq!(shown(&filmstrip(5), &main), [0, 0, 1, 1, 0]);
        assert_eq!(shown(&still(1.5), &main), [1]);
        assert_eq!(shown(&still(2.0), &main), [0]);
        assert_eq!(Posing::Rest.poses(&main).unwrap(), None);
    }

    #[test]
    fn a_video_samples_each_frame_through_the_last_before_the_end() {
        let main = flipbook(&[("flicker", &[0.0, 1.0, 2.0], &[0, 1, 0])]);

        assert_eq!(shown(&video(1), &main), [0, 1, 0]);
        assert_eq!(shown(&video(2), &main), [0, 0, 1, 1, 0]);

        let short = flipbook(&[("flicker", &[0.0, 1.0, 1.25], &[0, 1, 0])]);

        // 1.5 seconds passes the end at 1.25, so the video stops at 1.
        assert_eq!(shown(&video(2), &short), [0, 0, 1]);
    }

    #[test]
    fn a_pose_errors_past_the_end_or_on_a_clip_the_document_lacks() {
        let main = flipbook(&[("flicker", &[0.0, 1.0], &[0, 1]), ("held", &[0.0], &[1])]);
        let error = |posing: Posing| posing.poses(&main).unwrap_err().to_string();

        assert!(
            error(still(1.5)).contains("--clip poses `flicker` at 1.5 seconds, past its end at 1")
        );
        assert!(
            error(Posing::Filmstrip {
                clip: "held".to_owned(),
                frames: NonZeroU32::new(4).unwrap(),
            })
            .contains("`held`, which ends at its start; give --clip held 0")
        );
        assert!(
            error(Posing::Still {
                clip: "wave".to_owned(),
                time: 0.0,
            })
            .contains(
                "--clip poses the clip `wave`, and the document's clips are `flicker`, `held`"
            )
        );

        assert!(
            error(Posing::Video {
                clip: "held".to_owned(),
                fps: NonZeroU32::new(30).unwrap(),
            })
            .contains("--video plays `held`, which ends at its start")
        );

        let blip = flipbook(&[("flicker", &[0.0, 0.25], &[0, 1])]);

        assert!(
            video(2)
                .poses(&blip)
                .unwrap_err()
                .to_string()
                .contains("its end at 0.25 seconds comes before the second frame")
        );

        let twice = flipbook(&[("flicker", &[0.0], &[0]), ("flicker", &[0.0], &[1])]);
        assert!(still(0.0).poses(&twice).is_err());
    }
}
