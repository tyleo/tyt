use crate::{
    Result,
    operations::object::{KeepRule, ResampleFactor},
};
use branded_id::U32Id;
use std::{cmp::Reverse, collections::HashMap};
use ty_math::{TyVector3I32, TyVector3U32};
use voxcore::{BVoxObject, Error as VoxError, VoxExt, VoxMain, VoxObject};

/// Merges each object's voxels into `factor` x `factor` x `factor` blocks of
/// the node's lattice, coarsening its grid by `factor`. The new grid covers
/// the old box: `origin` rounds down and the far corner rounds up to the
/// coarse lattice. A node scale of `factor` then keeps the object's place in
/// the scene. `keep` decides whether a block is live by how many of its cells
/// are, with a cell outside the old grid counting as empty. A live block takes
/// the samples most of its live cells share. A tie goes to the earliest cell
/// in raster order. Errors when an id is not one of the main's objects.
pub fn downsample_objects<T: VoxExt>(
    main: &mut VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    factor: ResampleFactor,
    keep: KeepRule,
) -> Result<()> {
    let factor = factor.get();

    for &object_id in object_ids {
        let Some(object) = main.object(object_id) else {
            return Err(VoxError::UnknownObject { object_id }.into());
        };

        let (new_origin, new_bounds) = coarse_box(object.origin(), object.bounds(), factor);

        let sources = block_sources(object, factor, keep);

        main.resample_object_voxels(object_id, new_bounds, |block| sources.get(&block).copied())?;

        main.set_object_origin(object_id, new_origin)?;
    }

    Ok(())
}

/// The coarse box covering the node-local box at `origin` of `bounds`, as
/// its origin and bounds. An axis of zero bounds stays empty.
fn coarse_box(
    origin: TyVector3I32,
    bounds: TyVector3U32,
    factor: u32,
) -> (TyVector3I32, TyVector3U32) {
    let lattice = TyVector3U32::splat(factor).as_i64vec3();

    let min = origin.as_i64vec3().div_euclid(lattice);

    // The far corner, rounded up to the lattice.
    let max = (origin.as_i64vec3() + bounds.as_i64vec3() + lattice - 1).div_euclid(lattice);

    let size = TyVector3U32::try_from(max - min).expect("a divided size stays within u32");

    (
        TyVector3I32::try_from(min).expect("a divided origin stays within i32"),
        TyVector3U32::select(bounds.cmpeq(TyVector3U32::ZERO), TyVector3U32::ZERO, size),
    )
}

/// Per coarse cell `keep` keeps live, the old cell it draws from.
fn block_sources(
    object: &VoxObject,
    factor: u32,
    keep: KeepRule,
) -> HashMap<TyVector3U32, TyVector3U32> {
    let layer_ids: Vec<_> = object.iter_layers().map(|(layer_id, _)| layer_id).collect();

    let lattice = TyVector3U32::splat(factor).as_i64vec3();

    // How far the old grid's min corner sits into its coarse cell.
    let shift = object.origin().as_i64vec3().rem_euclid(lattice);

    // Per coarse cell, per samples row its live cells hold, how many hold it
    // and the first in raster order that does.
    let mut tallies: HashMap<TyVector3U32, HashMap<Vec<_>, (u128, _)>> = HashMap::new();

    for voxel_id in object.iter_live() {
        let position = object
            .voxel_position(voxel_id)
            .expect("a live voxel is within the grid");

        let block = TyVector3U32::try_from((position.as_i64vec3() + shift) / lattice)
            .expect("a coarse cell index fits u32");

        let samples: Vec<_> = layer_ids
            .iter()
            .map(|&layer_id| {
                object
                    .voxel_material(voxel_id, layer_id)
                    .expect("a live voxel samples every layer")
            })
            .collect();

        let tally = tallies.entry(block).or_default();

        tally.entry(samples).or_insert((0, voxel_id)).0 += 1;
    }

    // `u128` holds `factor^3` exactly for every `u32` factor.
    let cells = u128::from(factor).pow(3);

    tallies
        .into_iter()
        .filter(|(_, tally)| {
            let live: u128 = tally.values().map(|&(count, _)| count).sum();

            match keep {
                KeepRule::All => live == cells,
                KeepRule::Any => true,
                KeepRule::Majority => live * 2 >= cells,
            }
        })
        .map(|(block, tally)| {
            let (_, first_id) = tally
                .into_values()
                .max_by_key(|&(count, first_id)| (count, Reverse(first_id)))
                .expect("a tallied block has a live cell");

            let source = object
                .voxel_position(first_id)
                .expect("a live voxel is within the grid");

            (block, source)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::object::{KeepRule, ResampleFactor, downsample_objects, upsample_objects},
        test_utilities::{HookRecorder, live_cells, two_material_scene},
    };
    use branded_id::U32Id;
    use ty_math::{TyVector3I32, TyVector3U32};
    use voxcore::VoxMain;

    const RULES: [KeepRule; 3] = [KeepRule::All, KeepRule::Any, KeepRule::Majority];

    fn factor(factor: u32) -> ResampleFactor {
        ResampleFactor::new(factor).unwrap()
    }

    fn downsample(main: &mut VoxMain<HookRecorder>, factor_value: u32, keep: KeepRule) {
        downsample_objects(main, &[U32Id::from_u32(0)], factor(factor_value), keep).unwrap();
    }

    /// Every cell of a `bounds` grid, live with material `material`.
    fn solid(bounds: TyVector3U32, material: u32) -> Vec<(TyVector3U32, u32)> {
        let mut cells = Vec::new();
        for x in 0..bounds.x {
            for y in 0..bounds.y {
                for z in 0..bounds.z {
                    cells.push((TyVector3U32::new(x, y, z), material));
                }
            }
        }
        cells
    }

    #[test]
    fn merges_blocks_onto_the_coarse_lattice() {
        for keep in RULES {
            // A solid `4 x 4 x 2` object at origin `(0, -4, 2)`, which every
            // factor-2 block covers whole.
            let mut main = two_material_scene(
                TyVector3U32::new(4, 4, 2),
                TyVector3I32::new(0, -4, 2),
                &solid(TyVector3U32::new(4, 4, 2), 0),
            );

            downsample(&mut main, 2, keep);

            let (_, object) = main.iter_objects().next().unwrap();

            assert_eq!(object.bounds(), TyVector3U32::new(2, 2, 1));
            assert_eq!(object.origin(), TyVector3I32::new(0, -2, 1));
            assert_eq!(live_cells(&main), solid(TyVector3U32::new(2, 2, 1), 0));
            assert_eq!(
                HookRecorder::events(&main),
                ["object 0 voxels resampled", "object 0 origin set"]
            );
            main.validate().unwrap();
        }
    }

    #[test]
    fn the_grid_grows_to_cover_an_origin_the_factor_does_not_divide() {
        // A solid `2 x 1 x 1` object at origin `(-1, 0, 0)` straddles two
        // factor-2 blocks, each with one live cell of its eight.
        let scene = || {
            two_material_scene(
                TyVector3U32::new(2, 1, 1),
                TyVector3I32::new(-1, 0, 0),
                &solid(TyVector3U32::new(2, 1, 1), 1),
            )
        };

        for (keep, want) in [
            (KeepRule::All, vec![]),
            (KeepRule::Any, solid(TyVector3U32::new(2, 1, 1), 1)),
            (KeepRule::Majority, vec![]),
        ] {
            let mut main = scene();

            downsample(&mut main, 2, keep);

            let (_, object) = main.iter_objects().next().unwrap();

            assert_eq!(object.bounds(), TyVector3U32::new(2, 1, 1));
            assert_eq!(object.origin(), TyVector3I32::new(-1, 0, 0));
            assert_eq!(live_cells(&main), want);
        }
    }

    #[test]
    fn a_block_takes_the_samples_most_of_its_live_cells_share() {
        // Of a `2 x 2 x 2` block, five cells sample material 1 and three
        // sample 0.
        let mut cells = solid(TyVector3U32::splat(2), 1);
        for (_, material) in &mut cells[..3] {
            *material = 0;
        }

        let mut main = two_material_scene(TyVector3U32::splat(2), TyVector3I32::ZERO, &cells);

        downsample(&mut main, 2, KeepRule::All);

        assert_eq!(live_cells(&main), [(TyVector3U32::ZERO, 1)]);
    }

    #[test]
    fn a_tie_goes_to_the_earliest_cell_in_raster_order() {
        // Four cells sample material 1, then four sample 0.
        let mut cells = solid(TyVector3U32::splat(2), 0);
        for (_, material) in &mut cells[..4] {
            *material = 1;
        }

        let mut main = two_material_scene(TyVector3U32::splat(2), TyVector3I32::ZERO, &cells);

        downsample(&mut main, 2, KeepRule::Majority);

        assert_eq!(live_cells(&main), [(TyVector3U32::ZERO, 1)]);
    }

    #[test]
    fn majority_keeps_a_block_at_least_half_live() {
        // A one-voxel-thick wall fills four of each block's eight cells.
        let mut main = two_material_scene(
            TyVector3U32::new(4, 4, 1),
            TyVector3I32::ZERO,
            &solid(TyVector3U32::new(4, 4, 1), 0),
        );

        downsample(&mut main, 2, KeepRule::Majority);

        let (_, object) = main.iter_objects().next().unwrap();

        assert_eq!(object.bounds(), TyVector3U32::new(2, 2, 1));
        assert_eq!(live_cells(&main), solid(TyVector3U32::new(2, 2, 1), 0));

        // A lone voxel fills one of eight.
        let mut main = two_material_scene(
            TyVector3U32::splat(2),
            TyVector3I32::ZERO,
            &[(TyVector3U32::ZERO, 0)],
        );

        downsample(&mut main, 2, KeepRule::Majority);

        assert!(live_cells(&main).is_empty());
    }

    #[test]
    fn an_upsample_downsamples_back_to_the_original() {
        let cells = [
            (TyVector3U32::new(0, 2, 1), 0),
            (TyVector3U32::new(2, 0, 0), 1),
            (TyVector3U32::new(2, 2, 2), 1),
        ];

        for keep in RULES {
            let mut main =
                two_material_scene(TyVector3U32::splat(3), TyVector3I32::new(-2, 5, 7), &cells);

            upsample_objects(&mut main, &[U32Id::from_u32(0)], factor(3)).unwrap();

            downsample(&mut main, 3, keep);

            let (_, object) = main.iter_objects().next().unwrap();

            assert_eq!(object.bounds(), TyVector3U32::splat(3));
            assert_eq!(object.origin(), TyVector3I32::new(-2, 5, 7));
            assert_eq!(live_cells(&main), cells);
            main.validate().unwrap();
        }
    }

    #[test]
    fn an_empty_axis_stays_empty() {
        let mut main =
            two_material_scene(TyVector3U32::new(4, 0, 4), TyVector3I32::new(3, 3, 3), &[]);

        downsample(&mut main, 2, KeepRule::Any);

        let (_, object) = main.iter_objects().next().unwrap();

        assert_eq!(object.bounds(), TyVector3U32::new(3, 0, 3));
        assert_eq!(object.origin(), TyVector3I32::new(1, 1, 1));
        main.validate().unwrap();
    }
}
