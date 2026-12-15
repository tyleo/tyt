use crate::{
    Error, Result,
    dependencies::sdf_doc::MapCells,
    operations::sdf_doc::{
        CheckedModel, Clarity, ObjectCells, ObjectSampler, PlaceNode, SdfMaterialProperties,
        SdfTileOptions, assemble_vox_main, fill_cells, material_clarities, placed_nodes,
    },
    utilities::{FillMode, VoxelFrame},
};
use branded_id::{IdSlice, IdVec, U32Id};
use sdfcore::{BSdfMaterial, SdfMain};
use ty_math::{TyPoseF64, TyQuaternionF64, TyVector3I32};
use voxcore::VoxMain;

/// The widest tile, whose 512^3 cells match the untiled grid cap.
const MOST_TILE: u32 = 512;

/// The voxj document of the model `main`, sampled one tile at a time under
/// `options`. Each tile that keeps a cell writes an object. The objects hold
/// the cells an untiled world-frame run writes. `dependencies` spreads each
/// step's cells across threads. Errors on a tile outside 1 to 512 cells, on a
/// flipbook part, and on the first failed check.
pub fn tiled_vox_main<D: MapCells>(
    dependencies: &D,
    main: &SdfMain,
    options: &SdfTileOptions,
) -> Result<VoxMain> {
    let parts = tiled_parts(dependencies, main, options)?;

    assemble_vox_main(
        main.state(),
        parts.objects,
        &parts.nodes,
        &parts.materials,
        parts.voxel_size,
    )
}

/// The objects and nodes of a tiled document.
struct TiledParts {
    objects: Vec<ObjectCells>,

    nodes: Vec<PlaceNode>,

    /// The properties of each material of the model.
    materials: IdVec<BSdfMaterial, SdfMaterialProperties>,

    /// The edge length of one cell, in meters.
    voxel_size: f64,
}

/// Samples the model `main` for [`tiled_vox_main`], which lists the errors.
fn tiled_parts<D: MapCells>(
    dependencies: &D,
    main: &SdfMain,
    options: &SdfTileOptions,
) -> Result<TiledParts> {
    if !(1..=MOST_TILE).contains(&options.tile) {
        return Err(Error::invalid(format!(
            "tile must span 1 to {MOST_TILE} cells, not {}",
            options.tile
        )));
    }

    let state = main.state();
    let CheckedModel {
        places,
        materials,
        shapes,
        voxel_size,
    } = CheckedModel::new(main, options.resolution)?;

    if let Some(place) = places.iter().find(|place| place.rest_frame.is_some()) {
        return Err(Error::invalid(format!(
            "{}: tile cannot cut a flipbook part",
            place.path.join("/")
        )));
    }

    let clarities = material_clarities(state, &materials);
    let mut objects = Vec::new();

    let nodes = placed_nodes(
        &places,
        VoxelFrame::World,
        voxel_size,
        |index, lattice_offset| {
            let place = &places[index];
            let pose = TyPoseF64::new(place.offset, TyQuaternionF64::IDENTITY);
            let name = place.path.last().expect("a place has a part");
            let first = objects.len();

            let object_ids = state.hierarchy_nodes[place.node_id.to_usize_id()]
                .child_object_ids()
                .expect("tiling checked that no part is a flipbook");

            for &object_id in object_ids {
                let sampler = ObjectSampler::new(
                    state,
                    &shapes,
                    object_id,
                    &place.path,
                    voxel_size,
                    pose,
                    false,
                );

                for_each_tile(dependencies, &sampler, options, &clarities, |cells| {
                    objects.extend(ObjectCells::new(name.clone(), &cells, lattice_offset));
                })?;
            }

            Ok((first..objects.len()).collect())
        },
    )?;

    if objects.is_empty() {
        return Err(Error::invalid(
            "model must hold a live cell, not only empty grids",
        ));
    }

    Ok(TiledParts {
        objects,
        nodes,
        materials,
        voxel_size,
    })
}

/// Samples each tile of `sampler`'s object and passes its kept cells to
/// `keep`. Tiles run x outermost from the least corner of the object's `add`
/// and `set` boxes. Tiles outside every box are skipped. Under surface fill a
/// tile also samples a one-cell border, so cells on a seam see their
/// neighbors. Errors on the first failed step.
fn for_each_tile<D: MapCells>(
    dependencies: &D,
    sampler: &ObjectSampler,
    options: &SdfTileOptions,
    clarities: &IdSlice<BSdfMaterial, Clarity>,
    mut keep: impl FnMut(Vec<(TyVector3I32, U32Id<BSdfMaterial>)>),
) -> Result<()> {
    let Some(reach) = sampler.reach() else {
        return Ok(());
    };

    let (min, max) = (
        sampler.lattice_cell(reach.min)?,
        sampler.lattice_cell(reach.max)?,
    );
    let halo = TyVector3I32::splat(match options.fill_mode {
        FillMode::Solid => 0,
        FillMode::Surface => 1,
    });
    let step = options.tile as usize;

    for x in (min.x..max.x).step_by(step) {
        for y in (min.y..max.y).step_by(step) {
            for z in (min.z..max.z).step_by(step) {
                let tile_min = TyVector3I32::new(x, y, z);
                let tile_max = tile_min
                    .saturating_add(TyVector3I32::splat(options.tile as i32))
                    .min(max);

                if !sampler.reaches(tile_min, tile_max) {
                    continue;
                }

                let grid_min = tile_min.saturating_sub(halo).max(min);
                let grid_max = tile_max.saturating_add(halo).min(max);
                let grid =
                    sampler.sample(dependencies, grid_min, (grid_max - grid_min).as_uvec3())?;

                // The border's cells only show which tile cells are exposed.
                keep(
                    fill_cells(&grid, options.fill_mode, clarities)
                        .filter(|(cell, _)| {
                            cell.cmpge(tile_min).all() && cell.cmplt(tile_max).all()
                        })
                        .collect(),
                );
            }
        }
    }

    Ok(())
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        dependencies::DependenciesImpl,
        operations::sdf_doc::{
            SdfTileOptions, add, all_sides, at_size, carve, coat, cuboid, fill_cells,
            flipbook_main, material_clarities, parts_main, sample,
            sdf_doc_voxelize::tiled_vox_main::tiled_parts, shared_leaf_main, single_part_main,
            tiled_vox_main, to_vox_main,
        },
        utilities::{FillMode, GridResolution},
    };
    use branded_id::U32Id;
    use sdfcore::{
        BSdfMaterial, SdfClip, SdfInterpolation, SdfMain, SdfMaterial, SdfProperty,
        SdfPropertyValue, SdfRigidTrack, SdfRigidTrackValues, SdfShape3d, SdfSide, SdfStep,
        SdfStepMaterial, SdfStepOnto, SdfStepWithin,
    };
    use std::collections::{HashMap, HashSet};
    use ty_math::TyVector3F64;
    use voxcore::{VoxMain, VoxRigidTrackValues};

    /// A cell by its part's name and lattice index.
    type CellKey = (String, [i32; 3]);

    fn material(index: u32) -> SdfStepMaterial {
        SdfStepMaterial::Material(U32Id::from_u32(index))
    }

    fn tile_options(voxel_size: f64, fill_mode: FillMode, tile: u32) -> SdfTileOptions {
        SdfTileOptions {
            resolution: GridResolution::VoxelSize(voxel_size),
            fill_mode,
            tile,
        }
    }

    /// A block with every step kind: a carved pit, a see-through pool, sloped
    /// and flat coats, a paint onto the block, and a `set` stud past it.
    fn block_main() -> SdfMain {
        let mut state = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [7.0, 4.0, 6.0]),
                SdfShape3d::Sphere {
                    center: TyVector3F64::new(3.5, 4.0, 3.0),
                    radius: 1.6,
                },
                cuboid([5.0, 1.0, 1.0], [6.0, 3.0, 5.0]),
                cuboid([0.0, 0.0, 0.0], [3.0, 2.0, 6.0]),
            ],
            vec![
                add("block", 0, 0),
                carve("pit", 1),
                add("pool", 2, 1),
                SdfStep::Coat {
                    name: "skin".to_string(),
                    material: material(0),
                    sides: all_sides(),
                    depth: 1.0,
                    slope: 45.0,
                    within: SdfStepWithin::Anywhere,
                    onto: SdfStepOnto::All,
                },
                SdfStep::Paint {
                    name: "stain".to_string(),
                    shape_id: U32Id::from_u32(3),
                    material: material(1),
                    onto: SdfStepOnto::Steps(vec![U32Id::from_u32(0)]),
                },
                SdfStep::Set {
                    name: "stud".to_string(),
                    points: vec![TyVector3F64::new(8.25, 0.25, 0.25)],
                    size: 0.5,
                    material: material(0),
                },
                coat("moss", 0, vec![SdfSide::PositiveY], 1.0),
            ],
        )
        .into_state();

        state.materials[U32Id::from_u32(1).to_usize_id()] = SdfMaterial::Material {
            properties: vec![SdfProperty {
                name: "transmission".to_string(),
                value: SdfPropertyValue::Float(1.0),
            }],
        };

        SdfMain::new(state).unwrap()
    }

    /// The cells an untiled run of `main` keeps under `fill_mode`, with their
    /// materials.
    fn untiled_cells(
        main: &SdfMain,
        voxel_size: f64,
        fill_mode: FillMode,
    ) -> HashMap<CellKey, U32Id<BSdfMaterial>> {
        let sampling = sample(&DependenciesImpl, main, &at_size(voxel_size)).unwrap();
        let clarities = material_clarities(main.state(), &sampling.materials);
        let mut parts = HashSet::new();
        let mut cells = HashMap::new();

        for place in &sampling.places {
            if !parts.insert(place.node_id) {
                continue;
            }

            for &grid_index in &place.grid_indices {
                let grid = &sampling.grids[grid_index];

                for (lattice_index, material_id) in fill_cells(grid, fill_mode, &clarities) {
                    let key = (place.path.last().unwrap().clone(), lattice_index.to_array());
                    assert_eq!(cells.insert(key, material_id), None);
                }
            }
        }

        cells
    }

    /// The cells the tiled objects of `main` hold, with their materials.
    fn tiled_cells(
        main: &SdfMain,
        voxel_size: f64,
        fill_mode: FillMode,
        tile: u32,
    ) -> HashMap<CellKey, U32Id<BSdfMaterial>> {
        let parts = tiled_parts(
            &DependenciesImpl,
            main,
            &tile_options(voxel_size, fill_mode, tile),
        )
        .unwrap();
        let mut cells = HashMap::new();

        for node in &parts.nodes {
            for &object_index in &node.object_indices {
                let object = &parts.objects[object_index];

                for (position, material_id) in &object.cells {
                    let lattice_index = object.min + position.as_ivec3();
                    let key = (node.name.clone(), lattice_index.to_array());
                    assert_eq!(
                        cells.insert(key, *material_id),
                        None,
                        "one tile holds a cell"
                    );
                }
            }
        }

        cells
    }

    /// The nodes, objects, and live voxels of `document`.
    fn described(document: &VoxMain) -> Vec<String> {
        let nodes = document.iter_hierarchy_nodes().map(|(_, node)| {
            format!(
                "{} {:?}: nodes {:?}, objects {:?}",
                node.name,
                node.transform,
                node.child_node_ids(),
                node.child_object_ids().unwrap()
            )
        });

        let objects = document.iter_objects().map(|(_, object)| {
            let samples: Vec<_> = object
                .iter_layers()
                .flat_map(|(layer_id, _)| object.iter_live_samples(layer_id).unwrap())
                .collect();

            format!(
                "{} from {:?} across {:?}: {samples:?}",
                object.name(),
                object.origin(),
                object.bounds()
            )
        });

        nodes
            .chain(objects)
            .chain([format!("{} palettes", document.palette_count())])
            .collect()
    }

    #[test]
    fn tiles_hold_the_cells_an_untiled_grid_keeps() {
        for (main, voxel_size) in [
            (block_main(), 0.5),
            (parts_main(), 1.0),
            (shared_leaf_main(2.0), 1.0),
        ] {
            for fill_mode in [FillMode::Solid, FillMode::Surface] {
                let untiled = untiled_cells(&main, voxel_size, fill_mode);
                assert!(!untiled.is_empty());

                for tile in [1, 2, 3, 5, 32] {
                    assert_eq!(
                        tiled_cells(&main, voxel_size, fill_mode, tile),
                        untiled,
                        "{fill_mode:?} at {tile} cells"
                    );
                }
            }
        }
    }

    #[test]
    fn parts_that_each_fit_one_tile_write_the_untiled_document() {
        for fill_mode in [FillMode::Solid, FillMode::Surface] {
            let sampling = sample(&DependenciesImpl, &parts_main(), &at_size(1.0)).unwrap();
            let untiled = to_vox_main(&parts_main(), &sampling, fill_mode).unwrap();

            let tiled = tiled_vox_main(
                &DependenciesImpl,
                &parts_main(),
                &tile_options(1.0, fill_mode, 32),
            )
            .unwrap();

            assert_eq!(described(&tiled), described(&untiled));
        }
    }

    #[test]
    fn each_tile_writes_an_object_under_its_part_node() {
        let document = tiled_vox_main(
            &DependenciesImpl,
            &block_main(),
            &tile_options(0.5, FillMode::Surface, 4),
        )
        .unwrap();
        assert_eq!(document.validate(), Ok(()));

        let nodes: Vec<_> = document.iter_hierarchy_nodes().collect();
        assert_eq!(nodes.len(), 1);
        assert_eq!(
            nodes[0].1.child_object_ids().unwrap().len(),
            document.iter_objects().count()
        );
        assert!(document.iter_objects().count() > 1);

        let voxels: usize = document
            .iter_objects()
            .map(|(_, object)| {
                assert_eq!(object.name(), "model");
                object.live_count()
            })
            .sum();
        assert_eq!(
            voxels,
            untiled_cells(&block_main(), 0.5, FillMode::Surface).len()
        );
    }

    #[test]
    fn a_tiled_part_may_outgrow_the_untiled_grid_cap() {
        // Two cells 600 cells apart along each axis span over 2^27 cells.
        let main = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
                cuboid([600.0, 600.0, 600.0], [601.0, 601.0, 601.0]),
            ],
            vec![add("near", 0, 0), add("far", 1, 0)],
        );

        let error = sample(&DependenciesImpl, &main, &at_size(1.0))
            .unwrap_err()
            .to_string();
        assert!(error.contains("must hold at most"), "{error}");

        let parts = tiled_parts(
            &DependenciesImpl,
            &main,
            &tile_options(1.0, FillMode::Solid, 64),
        )
        .unwrap();
        assert_eq!(parts.objects.len(), 2);
    }

    #[test]
    fn a_tile_outside_one_to_512_cells_errors() {
        for tile in [0, 513] {
            let error = tiled_vox_main(
                &DependenciesImpl,
                &parts_main(),
                &tile_options(1.0, FillMode::Solid, tile),
            )
            .unwrap_err()
            .to_string();

            assert!(
                error.contains(&format!("tile must span 1 to 512 cells, not {tile}")),
                "{error}"
            );
        }
    }

    #[test]
    fn a_flipbook_part_errors() {
        assert_eq!(
            tiled_vox_main(
                &DependenciesImpl,
                &flipbook_main(),
                &tile_options(1.0, FillMode::Solid, 64),
            )
            .unwrap_err()
            .to_string(),
            "model/pebble: tile cannot cut a flipbook part"
        );
    }

    #[test]
    fn a_tiled_document_carries_the_clips() {
        let mut state = parts_main().into_state();

        state.clips.push(SdfClip {
            name: "hop".to_owned(),
            rigid_tracks: vec![SdfRigidTrack {
                node_id: U32Id::from_u32(2),
                interpolation: SdfInterpolation::Step,
                times: vec![0.0],
                values: SdfRigidTrackValues::Offset(vec![TyVector3F64::new(0.0, 1.0, 0.0)]),
            }],
            ..SdfClip::default()
        });

        let document = tiled_vox_main(
            &DependenciesImpl,
            &SdfMain::new(state).unwrap(),
            &tile_options(1.0, FillMode::Solid, 2),
        )
        .unwrap();

        let (_, clip) = document.iter_clips().next().unwrap();
        let node = document
            .hierarchy_node(clip.rigid_tracks[0].node_id)
            .unwrap();

        assert_eq!(node.name, "model");
        assert_eq!(
            clip.rigid_tracks[0].values,
            VoxRigidTrackValues::Position(vec![TyVector3F64::new(0.0, 1.0, 0.0)])
        );
    }
}
