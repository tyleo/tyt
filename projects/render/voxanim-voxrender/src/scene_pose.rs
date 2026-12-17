use crate::check_rigid;
use branded_id::U32Id;
use voxanim::ShowPose;
use voxcore::{BVoxObject, VoxClipPose, VoxExt, VoxMain};
use voxrender::{RenderScene, posed_placements};

/// A scene that [`RenderScene::from_vox_main`] built from `main`'s objects
/// `object_ids` at `scene_scale`, whose placements move to each pose it
/// shows.
pub struct ScenePose<'a, T: VoxExt> {
    pub main: &'a VoxMain<T>,

    pub object_ids: &'a [U32Id<BVoxObject>],

    pub scene_scale: f64,

    pub scene: &'a mut RenderScene,
}

impl<T: VoxExt> ShowPose for ScenePose<'_, T> {
    fn show_pose(&mut self, pose: &VoxClipPose) -> Result<(), String> {
        check_rigid(pose)?;

        let placements = posed_placements(self.main, self.object_ids, self.scene_scale, pose)
            .map_err(|error| error.to_string())?;

        let placement_ids: Vec<_> = self.scene.iter_placements().map(|(id, _)| id).collect();

        if placement_ids.len() != placements.len() {
            return Err(format!(
                "the scene holds {} placements where the pose places {}",
                placement_ids.len(),
                placements.len()
            ));
        }

        for (placement_id, placement) in placement_ids.into_iter().zip(placements) {
            let object_id = (self.scene.placement(placement_id))
                .expect("the id is one of the scene's")
                .object_id;

            if object_id != placement.object_id {
                return Err(format!(
                    "the scene places object {} where the pose places object {}",
                    object_id.to_u32(),
                    placement.object_id.to_u32()
                ));
            }

            (self.scene)
                .set_placement_transform(placement_id, placement.transform)
                .map_err(|error| error.to_string())?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::ScenePose;
    use ty_math::{TyVector3F64, TyVector3U32};
    use voxanim::ClipPlayer;
    use voxcore::{
        VoxClip, VoxHierarchyNode, VoxHierarchyNodeKind, VoxInterpolation, VoxMain, VoxObject,
        VoxRigidTrack, VoxRigidTrackValues,
    };
    use voxrender::RenderScene;

    #[test]
    fn a_scene_takes_the_placements_of_the_pose_it_shows() {
        let mut main: VoxMain = VoxMain::default();
        let object = VoxObject::new("box".to_owned(), TyVector3U32::ONE).unwrap();
        let object_id = main.retain_object(object).unwrap();

        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![object_id],
                },
                ..Default::default()
            })
            .unwrap();

        main.set_root_hierarchy_node_ids(vec![node_id]).unwrap();

        let clip_id = main
            .retain_clip(VoxClip {
                name: "rise".to_owned(),
                rigid_tracks: vec![VoxRigidTrack {
                    node_id,
                    interpolation: VoxInterpolation::Linear,
                    times: vec![0.0, 1.0],
                    values: VoxRigidTrackValues::Position(vec![
                        TyVector3F64::ZERO,
                        TyVector3F64::new(0.0, 2.0, 0.0),
                    ]),
                }],
                ..VoxClip::default()
            })
            .unwrap();

        let mut scene = RenderScene::from_vox_main(&main, &[object_id], 1.0).unwrap();
        let mut player = ClipPlayer::new(main.state(), clip_id).unwrap();

        player.advance(0.5).unwrap();

        let mut pose = ScenePose {
            main: &main,
            object_ids: &[object_id],
            scene_scale: 1.0,
            scene: &mut scene,
        };

        player.show(&mut pose, main.state()).unwrap();

        let (_, placement) = scene.iter_placements().next().unwrap();

        assert_eq!(placement.object_id, object_id);
        assert_eq!(
            placement.transform.position,
            TyVector3F64::new(0.0, 1.0, 0.0)
        );
    }
}
