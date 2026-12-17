use crate::{Error, RenderPlacement, Result};
use branded_id::U32Id;
use std::{collections::HashSet, slice};
use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3F64, TyVector3I32};
use voxcore::{
    BVoxHierarchyNode, BVoxObject, Error as VoxError, VoxClipPose, VoxExt, VoxHierarchyNodeKind,
    VoxMain,
};

/// The placements
/// [`RenderScene::from_posed_vox_main`](crate::RenderScene::from_posed_vox_main)
/// retains for the same arguments, in its order. Errors as it does on
/// `scene_scale`, `object_ids`, and the nodes and frames of `pose`.
pub fn posed_placements<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    scene_scale: f64,
    pose: &VoxClipPose,
) -> Result<Vec<RenderPlacement>> {
    if !(scene_scale.is_finite() && scene_scale > 0.0) {
        return Err(Error::SceneScale { scene_scale });
    }

    let mut placed = HashSet::new();

    for &object_id in object_ids {
        if main.object(object_id).is_none() {
            return Err(Error::UnknownVoxObject { object_id });
        }

        if !placed.insert(object_id) {
            return Err(Error::DuplicateObject { object_id });
        }
    }

    check_pose(main, pose)?;

    let mut walk = Walk {
        pose,
        scene_scale,
        placed: &placed,
        reached: HashSet::new(),
        placements: Vec::new(),
    };

    for &root_id in main.root_hierarchy_node_ids() {
        walk.place(main, root_id, &TyTransformF64::IDENTITY);
    }

    let Walk {
        reached,
        mut placements,
        ..
    } = walk;

    for &object_id in object_ids {
        if reached.contains(&object_id) {
            continue;
        }

        let origin = main
            .object(object_id)
            .expect("the ids are the main's")
            .origin();

        placements.push(RenderPlacement {
            object_id,
            transform: placement_transform(&TyTransformF64::IDENTITY, origin, scene_scale),
        });
    }

    Ok(placements)
}

/// Errors when `pose` drives a node `main` lacks, or shows a frame its node
/// does not hold.
fn check_pose<T: VoxExt>(main: &VoxMain<T>, pose: &VoxClipPose) -> Result<()> {
    for node_field in &pose.node_fields {
        if main.hierarchy_node(node_field.node_id).is_none() {
            return Err(VoxError::UnknownHierarchyNode {
                node_id: node_field.node_id,
            }
            .into());
        }
    }

    for flipbook in &pose.flipbook_frames {
        let Some(node) = main.hierarchy_node(flipbook.node_id) else {
            return Err(VoxError::UnknownHierarchyNode {
                node_id: flipbook.node_id,
            }
            .into());
        };

        let VoxHierarchyNodeKind::Flipbook { frame_ids, .. } = &node.kind else {
            return Err(Error::PoseFrame {
                node_id: flipbook.node_id,
                frame: flipbook.frame,
            });
        };

        if flipbook.frame >= frame_ids.len() {
            return Err(Error::PoseFrame {
                node_id: flipbook.node_id,
                frame: flipbook.frame,
            });
        }
    }

    Ok(())
}

/// A walk of the hierarchy placing the objects.
struct Walk<'a> {
    pose: &'a VoxClipPose,

    scene_scale: f64,

    /// The objects the walk places.
    placed: &'a HashSet<U32Id<BVoxObject>>,

    /// Every object a node holds, a flipbook's hidden frames included.
    reached: HashSet<U32Id<BVoxObject>>,

    placements: Vec<RenderPlacement>,
}

impl Walk<'_> {
    /// Places every object `node_id` shows under `parent`, the world
    /// transform of its parent path, then walks its child nodes in order.
    fn place<T: VoxExt>(
        &mut self,
        main: &VoxMain<T>,
        node_id: U32Id<BVoxHierarchyNode>,
        parent: &TyTransformF64,
    ) {
        let node = main
            .hierarchy_node(node_id)
            .expect("a walked node is one of the main's");

        let shown = match &node.kind {
            VoxHierarchyNodeKind::Node {
                child_object_ids, ..
            } => child_object_ids.as_slice(),

            VoxHierarchyNodeKind::Flipbook {
                rest_frame,
                frame_ids,
            } => {
                let frame = self
                    .pose
                    .flipbook_frames
                    .iter()
                    .find(|flipbook| flipbook.node_id == node_id)
                    .map_or(*rest_frame, |flipbook| flipbook.frame);

                slice::from_ref(
                    frame_ids
                        .get(frame)
                        .expect("check_pose checked each frame a pose shows"),
                )
            }
        };

        self.reached.extend(node.placed_object_ids());

        let world = parent.compose(&self.pose.node_transform(node_id, node.transform));

        for &object_id in shown {
            if !self.placed.contains(&object_id) {
                continue;
            }

            let origin = main
                .object(object_id)
                .expect("a placed object is one of the main's")
                .origin();

            self.placements.push(RenderPlacement {
                object_id,
                transform: placement_transform(&world, origin, self.scene_scale),
            });
        }

        for &child_id in node.child_node_ids() {
            self.place(main, child_id, &world);
        }
    }
}

/// The grid-to-world transform of an object at `origin` under the node path
/// `world`, at `scene_scale` times its size. Scaling every node position by the
/// scene scale is one uniform scale of the whole path, so the path's position
/// scales and the grid units fold into the placement's scale.
fn placement_transform(
    world: &TyTransformF64,
    origin: TyVector3I32,
    scene_scale: f64,
) -> TyTransformF64 {
    let scaled = TyTransformF64 {
        position: world.position * scene_scale,
        ..*world
    };

    scaled.compose(&TyTransformF64::new(
        origin.as_dvec3() * scene_scale,
        TyQuaternionF64::IDENTITY,
        TyVector3F64::splat(scene_scale),
    ))
}

#[cfg(test)]
mod tests {
    use crate::{Error, RenderPlacement, RenderScene, posed_placements};
    use branded_id::U32Id;
    use ty_math::{TyTransformF64, TyVector3F64, TyVector3U32};
    use voxcore::{
        BVoxHierarchyNode, BVoxObject, VoxClipPose, VoxHierarchyNode, VoxHierarchyNodeKind,
        VoxMain, VoxNodeField, VoxObject, VoxTransformField,
    };

    /// A document whose object `arm` hangs from a shoulder node that two
    /// roots hold, beside an object `lone` no node holds. Returns the
    /// document, the shoulder, `arm`, and `lone`.
    fn hung_main() -> (
        VoxMain,
        U32Id<BVoxHierarchyNode>,
        U32Id<BVoxObject>,
        U32Id<BVoxObject>,
    ) {
        let mut main: VoxMain = VoxMain::default();
        let object = |name: &str| VoxObject::new(name.to_owned(), TyVector3U32::ONE).unwrap();
        let arm_id = main.retain_object(object("arm")).unwrap();
        let lone_id = main.retain_object(object("lone")).unwrap();

        let shoulder_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![arm_id],
                },
                ..Default::default()
            })
            .unwrap();

        let root = |x: f64| VoxHierarchyNode {
            transform: TyTransformF64 {
                position: TyVector3F64::new(x, 0.0, 0.0),
                ..TyTransformF64::IDENTITY
            },
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: vec![shoulder_id],
                child_object_ids: Vec::new(),
            },
            ..Default::default()
        };

        let left_id = main.retain_hierarchy_node(root(-1.0)).unwrap();
        let right_id = main.retain_hierarchy_node(root(1.0)).unwrap();

        main.set_root_hierarchy_node_ids(vec![left_id, right_id])
            .unwrap();

        (main, shoulder_id, arm_id, lone_id)
    }

    #[test]
    fn posed_placements_follow_the_pose_in_the_scenes_order() {
        let (main, shoulder_id, arm_id, lone_id) = hung_main();

        let pose = VoxClipPose {
            node_fields: vec![VoxNodeField {
                node_id: shoulder_id,
                field: VoxTransformField::Position(TyVector3F64::new(0.0, 2.0, 0.0)),
            }],
            ..VoxClipPose::default()
        };

        let placements = posed_placements(&main, &[arm_id, lone_id], 1.0, &pose).unwrap();

        let positions: Vec<_> = (placements.iter())
            .map(|placement| (placement.object_id, placement.transform.position))
            .collect();

        assert_eq!(
            positions,
            [
                (arm_id, TyVector3F64::new(-1.0, 2.0, 0.0)),
                (arm_id, TyVector3F64::new(1.0, 2.0, 0.0)),
                (lone_id, TyVector3F64::ZERO),
            ]
        );

        let scene =
            RenderScene::from_posed_vox_main(&main, &[arm_id, lone_id], 1.0, &pose).unwrap();
        let retained: Vec<RenderPlacement> = (scene.iter_placements())
            .map(|(_, placement)| *placement)
            .collect();

        assert_eq!(placements, retained);
    }

    #[test]
    fn posed_placements_refuse_an_object_listed_twice() {
        let (main, _, arm_id, _) = hung_main();

        assert_eq!(
            posed_placements(&main, &[arm_id, arm_id], 1.0, &VoxClipPose::default()),
            Err(Error::DuplicateObject { object_id: arm_id })
        );
    }
}
