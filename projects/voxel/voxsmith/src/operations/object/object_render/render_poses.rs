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
use voxrender::{BRenderView, Render, RenderScene};

/// Renders the objects `object_ids` of `main` in each pose of `poses` under
/// `record` through `dependencies`, one image per view and pose, as
/// [`render`](crate::operations::object::render) renders them at rest. The
/// views and lights resolve once, framing the model at rest and in every
/// pose, so the model moves through one fixed frame. Errors as `render` does,
/// and when a pose drives something `main` lacks.
pub fn render_poses<D: Render, T: VoxExt>(
    dependencies: &D,
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    record: &RenderRecord,
    poses: &[VoxClipPose],
) -> Result<Vec<IdVec<BRenderView, RenderedView>>> {
    check_object_ids(main, object_ids.iter().copied(), "renders")?;

    check_render_record(record)?;

    let rest = RenderScene::from_vox_main(main, object_ids, record.scene_scale)?;

    let scenes = poses
        .iter()
        .map(|pose| {
            Ok(RenderScene::from_posed_vox_main(
                main,
                object_ids,
                record.scene_scale,
                pose,
            )?)
        })
        .collect::<Result<Vec<_>>>()?;

    let framed: Vec<_> = iter::once(&rest).chain(&scenes).collect();

    let views = resolve_render_views(main, object_ids, record, &framed)?;

    scenes
        .into_iter()
        .map(|scene| draw_render_views(dependencies, scene, &views, record))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::{
        dependencies::DependenciesImpl,
        operations::object::{
            BackgroundRecord, FitOrFixed, LightRecord, PoseTransform, RenderRecord, Rotation,
            RotationTransform, ViewProjection, ViewRecord, render, render_poses,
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
        let posed = render_poses(
            &DependenciesImpl,
            &main,
            &bar_ids,
            &record,
            &[lift(node_id, 0.0), lift(node_id, 3.0)],
        )
        .unwrap();

        let [low, high] = posed.as_slice() else {
            panic!("one render per pose");
        };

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

        assert!(render(&DependenciesImpl, &main, &[far_id], &record).is_err());

        let posed = render_poses(&DependenciesImpl, &main, &[far_id], &record, &[shown]).unwrap();
        let front = U32Id::<BRenderView>::from_u32(0).to_usize_id();

        assert!(shows_the_model(&posed[0][front].image));
    }
}
