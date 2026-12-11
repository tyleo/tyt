use crate::{Error, Result};
use branded_id::U32Id;
use ty_math::{TyVector3I32, TyVector3U32};
use voxcore::{BVoxObject, Error as VoxError, VoxExt, VoxMain};

/// Sets each object's build volume to the node-local box from `min` to `max`,
/// the box `node list --show-edit-bounds` prints. The object takes
/// `origin = min` and `bounds = max - min`, and its voxels shift in the grid so
/// no voxel moves in the scene. Errors if:
///
/// 1. `max` is below `min` on some axis
/// 2. an id is not one of the main's objects
/// 3. a live voxel would fall outside the box
pub fn set_edit_bounds<T: VoxExt>(
    main: &mut VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    min: TyVector3I32,
    max: TyVector3I32,
) -> Result<()> {
    let Ok(bounds) = TyVector3U32::try_from(max.as_i64vec3() - min.as_i64vec3()) else {
        return Err(Error::invalid(format!(
            "edit bounds max {max} is below min {min}"
        )));
    };

    for &object_id in object_ids {
        let Some(object) = main.object(object_id) else {
            return Err(VoxError::UnknownObject { object_id }.into());
        };

        let origin = object.origin();

        for voxel_id in object.iter_live() {
            let position = object
                .voxel_position(voxel_id)
                .expect("a live voxel is within the grid");

            let local = origin.as_i64vec3() + position.as_i64vec3();

            if local.cmplt(min.as_i64vec3()).any() || local.cmpge(max.as_i64vec3()).any() {
                return Err(Error::invalid(format!(
                    "object \"{}\" has a live voxel at grid {position} that falls outside \
                     edit bounds {min} to {max}",
                    object.name()
                )));
            }
        }

        main.remap_object_voxels(object_id, bounds, |position| {
            TyVector3I32::try_from(position.as_i64vec3() + origin.as_i64vec3() - min.as_i64vec3())
                .expect("a voxel inside the box lands inside the new grid")
        })?;

        main.set_object_origin(object_id, min)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::object::set_edit_bounds,
        test_utilities::{HookRecorder, live_cells, two_material_scene},
    };
    use branded_id::U32Id;
    use ty_math::{TyVector3I32, TyVector3U32};
    use voxcore::VoxMain;

    /// A `4 x 8 x 4` object at the zero origin with live voxels at its two
    /// far corners, `(0, 0, 0)` and `(3, 7, 3)`.
    fn crate_scene() -> VoxMain<HookRecorder> {
        two_material_scene(
            TyVector3U32::new(4, 8, 4),
            TyVector3I32::ZERO,
            &[(TyVector3U32::ZERO, 0), (TyVector3U32::new(3, 7, 3), 1)],
        )
    }

    #[test]
    fn grows_the_box_without_moving_a_voxel() {
        let mut main = crate_scene();

        // The README example: 2 voxels of margin on -x.
        set_edit_bounds(
            &mut main,
            &[U32Id::from_u32(0)],
            TyVector3I32::new(-2, 0, 0),
            TyVector3I32::new(4, 8, 4),
        )
        .unwrap();

        let (_, object) = main.iter_objects().next().unwrap();

        assert_eq!(object.bounds(), TyVector3U32::new(6, 8, 4));
        assert_eq!(object.origin(), TyVector3I32::new(-2, 0, 0));
        assert_eq!(
            live_cells(&main),
            [
                (TyVector3U32::new(2, 0, 0), 0),
                (TyVector3U32::new(5, 7, 3), 1)
            ]
        );
        assert_eq!(
            HookRecorder::events(&main),
            ["object 0 voxels remapped", "object 0 origin set"]
        );
        main.validate().unwrap();
    }

    #[test]
    fn a_voxel_outside_the_box_is_an_error_that_changes_nothing() {
        let mut main = crate_scene();

        assert!(
            set_edit_bounds(
                &mut main,
                &[U32Id::from_u32(0)],
                TyVector3I32::new(0, 0, 0),
                TyVector3I32::new(3, 8, 4),
            )
            .is_err()
        );

        assert_eq!(
            main.object(U32Id::from_u32(0)).unwrap().bounds(),
            TyVector3U32::new(4, 8, 4)
        );
        assert!(HookRecorder::events(&main).is_empty());
    }

    #[test]
    fn max_below_min_is_an_error() {
        let mut main = crate_scene();

        assert!(
            set_edit_bounds(
                &mut main,
                &[U32Id::from_u32(0)],
                TyVector3I32::new(0, 0, 0),
                TyVector3I32::new(4, -1, 4),
            )
            .is_err()
        );
    }
}
