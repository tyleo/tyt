use crate::{check_rigid, wgpu::ViewMovers};
use voxanim::ShowPose;
use voxcore::{VoxClipPose, VoxMain};
use voxrender::posed_placements;
use voxrender_wgpu::BoxView;

/// A view of `document` whose placements `movers` move to each pose it
/// shows.
pub struct ViewPose<'a> {
    pub document: &'a VoxMain,

    pub movers: &'a ViewMovers,

    pub view: &'a mut BoxView,
}

impl ShowPose for ViewPose<'_> {
    fn show_pose(&mut self, pose: &VoxClipPose) -> Result<(), String> {
        check_rigid(pose)?;

        let placements = posed_placements(self.document, &self.movers.object_ids, 1.0, pose)
            .map_err(|error| error.to_string())?;

        // How many of each object's placements have moved.
        let mut moved = vec![0; self.movers.movers.len()];

        for placement in placements {
            let place = self.movers.places[&placement.object_id];

            let Some(&mover) = self.movers.movers[place].get(moved[place]) else {
                return Err(format!(
                    "the pose places object {} more often than the view does",
                    placement.object_id.to_u32()
                ));
            };

            moved[place] += 1;
            self.view.move_to(mover, placement.transform);
        }

        Ok(())
    }
}
