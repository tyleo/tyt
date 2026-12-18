use crate::{
    Result,
    operations::object::{
        RenderRecord, RenderedView, check_object_ids, check_render_record, draw_render_views,
        resolve_render_views,
    },
};
use branded_id::{IdVec, U32Id};
use std::iter;
use voxcore::{BVoxObject, VoxClipPose, VoxExt, VoxMain};
use voxrender::{BRenderView, PosedScene, Render, RenderLight, RenderPlacement, RenderView};

/// Renders the objects of a document in poses of its clips, as
/// [`render`](crate::operations::object::render) renders them at rest. The
/// views and lights resolve once, framing the model at rest and in every pose
/// the renderer is made for, so the model moves through one fixed frame. One
/// scene serves every pose.
pub struct PoseRenderer<'a, D, T> {
    dependencies: &'a D,

    record: &'a RenderRecord,

    scene: PosedScene<'a, T>,

    views: Vec<(RenderView, Vec<RenderLight>)>,
}

impl<'a, D: Render, T: VoxExt> PoseRenderer<'a, D, T> {
    /// A renderer of the objects `object_ids` of `main` under `record` through
    /// `dependencies`, framed for the model at rest and in each pose of
    /// `poses`. Errors as `render` does, and when a pose drives something
    /// `main` lacks.
    pub fn new(
        dependencies: &'a D,
        main: &'a VoxMain<T>,
        object_ids: &'a [U32Id<BVoxObject>],
        record: &'a RenderRecord,
        poses: &[VoxClipPose],
    ) -> Result<Self> {
        check_object_ids(main, object_ids.iter().copied(), "renders")?;

        check_render_record(record)?;

        let mut scene = PosedScene::new(main, object_ids, record.scene_scale)?;
        let rest = placements(&scene);

        let posed = poses.iter().map(|pose| {
            scene.pose(pose)?;

            Ok(placements(&scene))
        });

        let views =
            resolve_render_views(main, object_ids, record, iter::once(Ok(rest)).chain(posed))?;

        Ok(Self {
            dependencies,
            record,
            scene,
            views,
        })
    }

    /// Renders the model in `pose`, one image per view. A pose the renderer
    /// was not made for can leave the frame. Errors when `pose` drives
    /// something the document lacks.
    pub fn render(&mut self, pose: &VoxClipPose) -> Result<IdVec<BRenderView, RenderedView>> {
        self.scene.pose(pose)?;

        draw_render_views(
            self.dependencies,
            self.scene.scene_mut(),
            &self.views,
            self.record,
        )
    }
}

/// The placements of `scene` in its last pose.
fn placements<T: VoxExt>(scene: &PosedScene<'_, T>) -> Vec<RenderPlacement> {
    scene
        .scene()
        .iter_placements()
        .map(|(_, &placement)| placement)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::{
        dependencies::DependenciesImpl,
        operations::object::{
            BackgroundRecord, FitOrFixed, LightRecord, PoseRenderer, PoseTransform, RenderRecord,
            Rotation, RotationTransform, ViewProjection, ViewRecord, render,
        },
        test_utilities::two_material_scene,
    };
    use branded_id::{IdVec, U32Id};
    use std::f64::consts::PI;
    use ty_math::{TyLinSrgbF64, TySrgbaU8, TyVector3F64, TyVector3I32, TyVector3U32};
    use voxcore::{
        BVoxHierarchyNode, VoxClipPose, VoxFlipbookFrame, VoxHierarchyNode, VoxHierarchyNodeKind,
        VoxNodeField, VoxObject, VoxTransformField,
    };
    use voxrender::{BRenderView, RenderBloom, RenderOcclusion, RenderOutput, RenderShadow};

    /// An 8 by 8 render of a front view under a shadowless headlight.
    fn record() -> RenderRecord {
        RenderRecord {
            width: 8,
            height: 8,
            background: BackgroundRecord::Color(TySrgbaU8::new(0, 0, 0, 0)),
            occlusion: RenderOcclusion::Corner,
            scene_scale: 1.0,
            bloom: RenderBloom::default(),
            views: IdVec::from(vec![ViewRecord {
                name: "front".to_owned(),
                transform: PoseTransform::Orbit {
                    azimuth: 0.0,
                    elevation: 0.0,
                    distance: FitOrFixed::Fit,
                    center: None,
                },
                projection: ViewProjection::Perspective { fov: 35.0 },
                select: Vec::new(),
            }]),
            lights: IdVec::from(vec![LightRecord::Directional {
                transform: RotationTransform::Camera {
                    rotation: Rotation::Angles {
                        azimuth: 0.0,
                        elevation: 0.0,
                    },
                },
                shadow: RenderShadow::None,
                color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
                strength: PI,
            }]),
        }
    }

    /// Whether `image` holds a pixel the model covers.
    fn shows_the_model(image: &RenderOutput) -> bool {
        image.pixels().iter().any(|pixel| pixel.alpha > 0)
    }

    /// A pose moving node `node_id` to `height` meters up.
    fn lift(node_id: U32Id<BVoxHierarchyNode>, height: f64) -> VoxClipPose {
        VoxClipPose {
            node_fields: vec![VoxNodeField {
                node_id,
                field: VoxTransformField::Position(TyVector3F64::new(0.0, height, 0.0)),
            }],
            ..VoxClipPose::default()
        }
    }

    #[test]
    fn one_framing_holds_the_model_at_rest_and_in_every_pose() {
        let mut main = two_material_scene(
            TyVector3U32::new(2, 1, 1),
            TyVector3I32::ZERO,
            &[(TyVector3U32::ZERO, 0), (TyVector3U32::X, 1)],
        );

        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                name: "slider".to_owned(),
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![U32Id::from_u32(0)],
                },
                ..Default::default()
            })
            .unwrap();
        main.push_root_hierarchy_node_id(node_id).unwrap();

        let record = record();
        let bar_ids = [U32Id::from_u32(0)];
        let front = U32Id::<BRenderView>::from_u32(0).to_usize_id();

        let rest = render(&DependenciesImpl, &main, &bar_ids, &record).unwrap();
        let poses = [lift(node_id, 0.0), lift(node_id, 3.0)];
        let mut renderer =
            PoseRenderer::new(&DependenciesImpl, &main, &bar_ids, &record, &poses).unwrap();

        let low = renderer.render(&poses[0]).unwrap();
        let high = renderer.render(&poses[1]).unwrap();

        // The framing pulls back from the rest render's to hold the lifted
        // bar, and both poses draw through it.
        assert_eq!(low[front].view, high[front].view);
        assert_ne!(low[front].view, rest[front].view);
        assert!(shows_the_model(&low[front].image));
        assert!(shows_the_model(&high[front].image));
    }

    #[test]
    fn a_pose_frames_a_flipbook_frame_the_rest_pose_hides() {
        let mut main = two_material_scene(
            TyVector3U32::new(2, 1, 1),
            TyVector3I32::ZERO,
            &[(TyVector3U32::ZERO, 0), (TyVector3U32::X, 1)],
        );

        let mut far = VoxObject::new("far".to_owned(), TyVector3U32::ONE).unwrap();
        far.retain_voxel(far.voxel_id(TyVector3U32::ZERO).unwrap(), &[])
            .unwrap();
        let far_id = main.retain_object(far).unwrap();

        let flipbook_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                name: "flame".to_owned(),
                kind: VoxHierarchyNodeKind::Flipbook {
                    rest_frame: 0,
                    frame_ids: vec![U32Id::from_u32(0), far_id],
                },
                ..Default::default()
            })
            .unwrap();
        main.push_root_hierarchy_node_id(flipbook_id).unwrap();

        let record = record();
        let shown = VoxClipPose {
            flipbook_frames: vec![VoxFlipbookFrame {
                node_id: flipbook_id,
                frame: 1,
            }],
            ..VoxClipPose::default()
        };

        let far_ids = [far_id];

        assert!(render(&DependenciesImpl, &main, &far_ids, &record).is_err());

        let poses = [shown];
        let mut renderer =
            PoseRenderer::new(&DependenciesImpl, &main, &far_ids, &record, &poses).unwrap();
        let posed = renderer.render(&poses[0]).unwrap();
        let front = U32Id::<BRenderView>::from_u32(0).to_usize_id();

        assert!(shows_the_model(&posed[front].image));
    }
}
