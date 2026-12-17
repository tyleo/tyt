use crate::{Error, Result, ShowPose};
use branded_id::U32Id;
use voxcore::{BVoxClip, VoxState};

/// Loops one of a document's clips.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipPlayer {
    clip_id: U32Id<BVoxClip>,

    /// The clip's length in seconds.
    duration: f64,

    time: f64,
}

impl ClipPlayer {
    /// A player at the start of `state`'s clip `clip_id`. Errors if
    /// `clip_id` is not one of `state`'s clips.
    pub fn new(state: &VoxState, clip_id: U32Id<BVoxClip>) -> Result<Self> {
        let clip = state.clip(clip_id).ok_or(Error::UnknownClip { clip_id })?;

        Ok(Self {
            clip_id,
            duration: clip.duration(),
            time: 0.0,
        })
    }

    /// The clip the player plays.
    pub fn clip_id(&self) -> U32Id<BVoxClip> {
        self.clip_id
    }

    /// The seconds into the clip.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Moves `seconds` further into the clip. Past the clip's end, the time
    /// wraps to its start. A clip with no length stays at its start. Errors
    /// if `seconds` is negative or not finite.
    pub fn advance(&mut self, seconds: f64) -> Result<()> {
        if !(seconds.is_finite() && seconds >= 0.0) {
            return Err(Error::Advance { seconds });
        }

        if self.duration > 0.0 {
            self.time = (self.time + seconds) % self.duration;
        }

        Ok(())
    }

    /// Shows the clip's pose at the player's time through `dependencies`.
    /// Errors if voxcore cannot sample the clip in `state`, or if
    /// `dependencies` cannot show the pose.
    pub fn show<D: ShowPose>(&self, dependencies: &mut D, state: &VoxState) -> Result<()> {
        let pose = state.sample_clip(self.clip_id, self.time)?;

        dependencies
            .show_pose(&pose)
            .map_err(|reason| Error::Show { reason })
    }
}

#[cfg(test)]
mod tests {
    use crate::{ClipPlayer, Error, ShowPose};
    use branded_id::U32Id;
    use ty_math::{TyTransformF64, TyVector3F64};
    use voxcore::{
        VoxClip, VoxClipPose, VoxHierarchyNode, VoxInterpolation, VoxMain, VoxRigidTrack,
        VoxRigidTrackValues,
    };

    /// The poses a player showed.
    #[derive(Default)]
    struct Shown(Vec<VoxClipPose>);

    impl ShowPose for Shown {
        fn show_pose(&mut self, pose: &VoxClipPose) -> Result<(), String> {
            self.0.push(pose.clone());

            Ok(())
        }
    }

    /// A document whose one clip slides node 0 from the origin to x 1 over
    /// half a second.
    fn sliding_main() -> VoxMain {
        let mut main: VoxMain = VoxMain::default();
        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        main.retain_clip(VoxClip {
            name: "slide".to_owned(),
            rigid_tracks: vec![VoxRigidTrack {
                node_id,
                interpolation: VoxInterpolation::Linear,
                times: vec![0.0, 0.5],
                values: VoxRigidTrackValues::Position(vec![TyVector3F64::ZERO, TyVector3F64::X]),
            }],
            ..VoxClip::default()
        })
        .unwrap();

        main
    }

    #[test]
    fn a_player_shows_its_clips_pose_at_its_time() {
        let main = sliding_main();
        let mut player = ClipPlayer::new(main.state(), U32Id::from_u32(0)).unwrap();
        let mut shown = Shown::default();

        player.advance(0.25).unwrap();
        player.show(&mut shown, main.state()).unwrap();

        let transform = shown.0[0].node_transform(U32Id::from_u32(0), TyTransformF64::IDENTITY);

        assert_eq!(transform.position, TyVector3F64::new(0.5, 0.0, 0.0));
    }

    #[test]
    fn a_player_wraps_past_its_clips_end() {
        let main = sliding_main();
        let mut player = ClipPlayer::new(main.state(), U32Id::from_u32(0)).unwrap();

        player.advance(0.375).unwrap();
        player.advance(0.375).unwrap();

        assert_eq!(player.time(), 0.25);
    }

    #[test]
    fn a_player_refuses_a_clip_the_document_lacks() {
        let main = sliding_main();

        assert_eq!(
            ClipPlayer::new(main.state(), U32Id::from_u32(1)),
            Err(Error::UnknownClip {
                clip_id: U32Id::from_u32(1)
            })
        );
    }

    #[test]
    fn a_player_refuses_to_advance_backward() {
        let main = sliding_main();
        let mut player = ClipPlayer::new(main.state(), U32Id::from_u32(0)).unwrap();

        assert_eq!(player.advance(-1.0), Err(Error::Advance { seconds: -1.0 }));
    }

    #[test]
    fn a_player_reports_a_pose_that_did_not_show() {
        struct Refusing;

        impl ShowPose for Refusing {
            fn show_pose(&mut self, _: &VoxClipPose) -> Result<(), String> {
                Err("no scene".to_owned())
            }
        }

        let main = sliding_main();
        let player = ClipPlayer::new(main.state(), U32Id::from_u32(0)).unwrap();

        assert_eq!(
            player.show(&mut Refusing, main.state()),
            Err(Error::Show {
                reason: "no scene".to_owned()
            })
        );
    }
}
