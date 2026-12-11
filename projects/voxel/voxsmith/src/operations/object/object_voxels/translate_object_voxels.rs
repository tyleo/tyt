use crate::{Error, Result};
use branded_id::U32Id;
use ty_math::TyVector3I32;
use voxcore::{BVoxObject, Error as VoxError, VoxExt, VoxMain};

/// Moves each object's voxels by `offset` within its grid. `origin` and
/// `bounds` stay. Errors when an id is not one of the main's objects or a live
/// voxel would leave the grid.
pub fn translate_object_voxels<T: VoxExt>(
    main: &mut VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    offset: TyVector3I32,
) -> Result<()> {
    for &object_id in object_ids {
        let Some(object) = main.object(object_id) else {
            return Err(VoxError::UnknownObject { object_id }.into());
        };

        let bounds = object.bounds();

        for voxel_id in object.iter_live() {
            let position = object
                .voxel_position(voxel_id)
                .expect("a live voxel is within the grid");

            let lands_inside = position
                .checked_add_signed(offset)
                .is_some_and(|moved| moved.cmplt(bounds).all());

            if !lands_inside {
                return Err(Error::invalid(format!(
                    "object \"{}\" has a live voxel at grid {position} that offset {offset} \
                     moves outside bounds {bounds}",
                    object.name()
                )));
            }
        }

        main.remap_object_voxels(object_id, bounds, |position| {
            TyVector3I32::try_from(position.as_i64vec3() + offset.as_i64vec3())
                .expect("a voxel inside the grid has an i32 position")
        })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::object::translate_object_voxels,
        test_utilities::{HookRecorder, live_cells, two_material_scene},
    };
    use branded_id::U32Id;
    use ty_math::{TyVector3I32, TyVector3U32};
    use voxcore::VoxMain;

    /// A `4 x 4 x 4` object with a live voxel at `(1, 1, 1)`.
    fn scene() -> VoxMain<HookRecorder> {
        two_material_scene(
            TyVector3U32::splat(4),
            TyVector3I32::ZERO,
            &[(TyVector3U32::splat(1), 1)],
        )
    }

    #[test]
    fn moves_voxels_within_the_grid() {
        let mut main = scene();

        translate_object_voxels(
            &mut main,
            &[U32Id::from_u32(0)],
            TyVector3I32::new(2, -1, 0),
        )
        .unwrap();

        let (_, object) = main.iter_objects().next().unwrap();

        assert_eq!(object.bounds(), TyVector3U32::splat(4));
        assert_eq!(object.origin(), TyVector3I32::ZERO);
        assert_eq!(live_cells(&main), [(TyVector3U32::new(3, 0, 1), 1)]);
        assert_eq!(HookRecorder::events(&main), ["object 0 voxels remapped"]);
        main.validate().unwrap();
    }

    #[test]
    fn a_voxel_leaving_the_grid_is_an_error_that_changes_nothing() {
        for offset in [TyVector3I32::new(3, 0, 0), TyVector3I32::new(0, 0, -2)] {
            let mut main = scene();

            assert!(translate_object_voxels(&mut main, &[U32Id::from_u32(0)], offset).is_err());
            assert_eq!(live_cells(&main), [(TyVector3U32::splat(1), 1)]);
            assert!(HookRecorder::events(&main).is_empty());
        }
    }
}
