use crate::{
    Error, Result,
    operations::sdf_doc::{
        Bounds3d, Clarity, FACE_OFFSETS, PlaceFrame, SdfCell, SdfGrid, SdfPlace, SdfSampling,
        SdfStepRecord, distinct_values, is_exposed, listed_meters, material_clarities, meters,
        shape2d_references, shape3d_references,
    },
    utilities::{FillMode, FlattenMode, VoxelFrame},
};
use branded_id::{IdSlice, U32Id};
use sdfcore::{
    BSdfHierarchyNode, BSdfMaterial, BSdfShape2d, BSdfShape3d, SdfAxes2d, SdfAxes3d, SdfMain,
    SdfShape2d, SdfShape3d, SdfState, SdfStep,
};
use std::{
    borrow::Cow,
    cell::LazyCell,
    cmp::Reverse,
    collections::{HashMap, HashSet, VecDeque},
    slice,
};
use ty_math::{
    TyPoseF64, TyQuaternionExt, TyQuaternionF64, TyVector3F64, TyVector3I32, ZERO_LENGTH_TOLERANCE,
};

/// The report on the grids of `sampling` for the voxj document `name` written
/// under `fill_mode` by model evaluation. A flipbook part shows its rest frame,
/// then each frame. Errors on grids sampled under the local frame or without
/// their writes recorded.
pub fn report(
    main: &SdfMain,
    sampling: &SdfSampling,
    fill_mode: FillMode,
    name: &str,
) -> Result<String> {
    if sampling.frame == VoxelFrame::Local {
        return Err(Error::invalid(
            "report must read grids sampled under the world frame, not the local frame",
        ));
    }

    if !sampling.writes_recorded {
        return Err(Error::invalid(
            "report must read grids sampled with their writes recorded",
        ));
    }

    let state = main.state();
    let voxel_size = sampling.voxel_size;

    let place_cells: Vec<HashSet<TyVector3I32>> = sampling
        .places
        .iter()
        .map(|place| {
            rest_grids(place)
                .iter()
                .flat_map(|&grid_index| live_cells(&sampling.grids[grid_index]))
                .collect()
        })
        .collect();

    let poses = world_poses(&sampling.places);
    let frames = PlaceFrame::of_places(&sampling.places, sampling.flatten != FlattenMode::None);

    // A place's cells sit in the frame of the place that keeps its node, and
    // places whose cells sit in frames of one pose share a lattice.
    let cell_poses: Vec<TyPoseF64> = frames.iter().map(|frame| poses[frame.owner]).collect();
    let (lattice_poses, lattice_of) = distinct_values(cell_poses.iter().copied());

    let mut covered: Vec<HashSet<TyVector3I32>> = vec![HashSet::new(); lattice_poses.len()];

    for (place_index, cells) in place_cells.iter().enumerate() {
        covered[lattice_of[place_index]].extend(cells);
    }

    let joins = ModelJoins::new(&covered, &lattice_poses, voxel_size);
    let pieces = joins.pieces();

    // A model in one piece leaves no part detached and lists no pieces.
    let piece_of: HashMap<(usize, TyVector3I32), usize> = match pieces.len() {
        0 | 1 => HashMap::new(),
        _ => pieces
            .iter()
            .enumerate()
            .flat_map(|(index, piece)| piece.iter().map(move |cell| (*cell, index)))
            .collect(),
    };
    let cell_refs: Vec<&HashSet<TyVector3I32>> = place_cells.iter().collect();
    let detached = detached_places(sampling, &cell_refs, &lattice_of, &piece_of, pieces.len());
    let rest_pieces = LazyCell::new(|| joins.place_pieces(&cell_refs, &lattice_of));

    // Whether each frame of each flipbook place leaves the part detached.
    let frame_detached: Vec<Vec<bool>> = sampling
        .places
        .iter()
        .enumerate()
        .map(|(place_index, place)| {
            let Some(rest_frame) = place.rest_frame else {
                return Vec::new();
            };

            place
                .grid_indices
                .iter()
                .enumerate()
                .map(|(frame, &grid_index)| {
                    if frame == rest_frame {
                        return detached[place_index];
                    }

                    let mut cells = cell_refs.clone();
                    let frame_cells = live_cells(&sampling.grids[grid_index]).collect();
                    cells[place_index] = &frame_cells;

                    joins.frame_detached(sampling, &cells, &lattice_of, &rest_pieces, place_index)
                })
                .collect()
        })
        .collect();

    let clarities = material_clarities(state, &sampling.materials);

    // The places whose rest grids fill each cell of each lattice with a
    // material that blocks light.
    let mut opaque_places: HashMap<(usize, TyVector3I32), Vec<usize>> = HashMap::new();

    for (place_index, place) in sampling.places.iter().enumerate() {
        for &grid_index in rest_grids(place) {
            for (cell, grid_cell) in grid_cells(&sampling.grids[grid_index]) {
                let Some(material_id) = grid_cell.material else {
                    continue;
                };

                if clarities[material_id.to_usize_id()] != Clarity::Opaque {
                    continue;
                }

                let places = opaque_places
                    .entry((lattice_of[place_index], cell))
                    .or_default();

                if places.last() != Some(&place_index) {
                    places.push(place_index);
                }
            }
        }
    }

    // The voxel counts read the cells the document holds.
    let place_voxels: Cow<[HashSet<TyVector3I32>]> = match fill_mode {
        FillMode::Solid => Cow::Borrowed(&place_cells[..]),

        FillMode::Surface => Cow::Owned(
            sampling
                .places
                .iter()
                .map(|place| {
                    rest_grids(place)
                        .iter()
                        .flat_map(|&grid_index| {
                            let grid = &sampling.grids[grid_index];

                            live_cells(grid).filter(|cell| is_exposed(grid, *cell, &clarities))
                        })
                        .collect()
                })
                .collect(),
        ),
    };

    // Each node holds its voxels apart, so voxels where nodes overlap count once
    // for each node.
    let mut node_voxels: Vec<HashSet<TyVector3I32>> = vec![HashSet::new(); place_voxels.len()];

    for (place_index, cells) in place_voxels.iter().enumerate() {
        node_voxels[frames[place_index].owner].extend(cells);
    }

    let voxel_count: u64 = node_voxels.iter().map(|cells| cells.len() as u64).sum();

    let roots: Vec<usize> = (0..sampling.places.len())
        .filter(|&index| sampling.places[index].parent.is_none())
        .collect();
    let lone_root = roots.len() == 1;

    let mut lists_per_name: HashMap<&str, usize> = HashMap::new();

    for place in &sampling.places {
        for &grid_index in rest_grids(place) {
            let object = &state.objects[sampling.grids[grid_index].object_id.to_usize_id()];

            for step_id in &object.step_ids {
                *lists_per_name
                    .entry(state.steps[step_id.to_usize_id()].name())
                    .or_default() += 1;
            }
        }
    }

    let place_label = |place_index: usize| {
        let path = &sampling.places[place_index].path;
        let parts = if lone_root { &path[1..] } else { &path[..] };

        parts.join("/")
    };

    let step_label = |place_index: usize, step: &SdfStep| {
        if lists_per_name[step.name()] < 2 {
            return step.name().to_owned();
        }

        [place_label(place_index).as_str(), step.name()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    };

    let extent = world_extent_fields(
        covered
            .iter()
            .enumerate()
            .flat_map(|(lattice, cells)| cells.iter().map(move |cell| (lattice, *cell))),
        &lattice_poses,
        voxel_size,
    );

    let pieces_label = match pieces.len() {
        1 => "1 piece".to_owned(),
        count => format!("{count} pieces"),
    };

    let mut lines = vec![ReportLine {
        kind: LineKind::Model,
        depth: 0,
        fields: [
            vec![
                Some(Field::Text(name.to_owned())),
                Some(Field::Text(format!(
                    "{} of {} m",
                    count_text(voxel_count, "voxel", "voxels"),
                    meters(voxel_size)
                ))),
                Some(Field::Text(pieces_label.clone())),
            ],
            extent,
        ]
        .concat(),
    }];

    let mut writer = ReportWriter {
        state,
        sampling,
        place_cells: &place_cells,
        place_voxels: &place_voxels,
        detached: &detached,
        frame_detached: &frame_detached,
        fill_mode,
        clarities: &clarities,
        frames: &frames,
        lattice_of: &lattice_of,
        opaque_places: &opaque_places,
        poses: &poses,
        cell_poses: &cell_poses,
        place_label: &place_label,
        step_label: &step_label,
        first_places: HashMap::new(),
        lines: &mut lines,
        checks: Vec::new(),
    };

    for &root in &roots {
        if lone_root {
            writer
                .first_places
                .insert(sampling.places[root].node_id, root);
            writer.contents(root, 1);
        } else {
            writer.place(root, 1);
        }
    }

    let mut checks = writer.checks;

    if pieces.len() > 1 {
        let mut sources: Vec<Vec<String>> = vec![Vec::new(); pieces.len()];

        for (place_index, place) in sampling.places.iter().enumerate() {
            for &grid_index in rest_grids(place) {
                let grid = &sampling.grids[grid_index];
                let object = &state.objects[grid.object_id.to_usize_id()];

                for (step_id, record) in object.step_ids.iter().zip(&grid.steps) {
                    let step = &state.steps[step_id.to_usize_id()];
                    let mut reached: Vec<usize> = live_written(grid, record)
                        .map(|cell| piece_of[&(lattice_of[place_index], cell)])
                        .collect();
                    reached.sort_unstable();
                    reached.dedup();

                    for piece_index in reached {
                        sources[piece_index].push(step_label(place_index, step));
                    }
                }
            }
        }

        let width = pieces.len().to_string().len();
        let mut piece_voxels = vec![0; pieces.len()];

        for (node, cells) in node_voxels.iter().enumerate() {
            for cell in cells {
                piece_voxels[piece_of[&(lattice_of[node], *cell)]] += 1;
            }
        }
        let mut folds: Vec<(String, Vec<usize>)> = Vec::new();
        let mut piece_lines = Vec::with_capacity(pieces.len());

        for (index, (piece, sources)) in pieces.iter().zip(sources).enumerate() {
            let from = format!("from {}", sources.join(", "));

            if index > 0 {
                match folds.iter_mut().find(|(fold, _)| *fold == from) {
                    Some((_, indices)) => indices.push(index),
                    None => folds.push((from.clone(), vec![index])),
                }
            }

            let line = ReportLine {
                kind: LineKind::Piece,
                depth: 1,
                fields: [
                    vec![
                        Some(Field::Text(format!("piece {:>width$}", index + 1))),
                        Some(count_field(piece_voxels[index], "voxel", "voxels")),
                    ],
                    world_extent_fields(piece.iter().copied(), &lattice_poses, voxel_size),
                    vec![Some(Field::Text(from))],
                ]
                .concat(),
            };

            lines.push(line.clone());
            piece_lines.push(line);
        }

        // Pieces from the same steps fold into one line, so a run of links or
        // bubbles reads once and a stray from another step stands apart.
        for (from, indices) in folds {
            if let [index] = indices[..] {
                checks.push(piece_lines[index].clone());
                continue;
            }

            let counts: Vec<u64> = indices.iter().map(|&index| piece_voxels[index]).collect();
            let least = counts.iter().min().expect("a fold holds pieces");
            let most = counts.iter().max().expect("a fold holds pieces");
            let size = if least == most {
                format!("{} each", count_text(*least, "voxel", "voxels"))
            } else {
                format!("{least} to {most} voxels")
            };

            checks.push(ReportLine {
                kind: LineKind::Piece,
                depth: 1,
                fields: [
                    vec![
                        Some(Field::Text(format!("{} pieces", indices.len()))),
                        Some(Field::Text(size)),
                    ],
                    world_extent_fields(
                        indices
                            .iter()
                            .flat_map(|&index| pieces[index].iter().copied()),
                        &lattice_poses,
                        voxel_size,
                    ),
                    vec![Some(Field::Text(from))],
                ]
                .concat(),
            });
        }
    }

    lines.push(ReportLine {
        kind: LineKind::Check,
        depth: 0,
        fields: vec![
            Some(Field::Text("check".to_owned())),
            Some(count_field(checks.len() as u64, "line", "lines")),
            Some(Field::Text(format!(
                "model {}, {pieces_label}",
                count_text(voxel_count, "voxel", "voxels")
            ))),
        ],
    });
    lines.extend(checks);

    Ok(layout(&lines))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LineKind {
    Check,

    Frame,

    /// A frame's step line in the check block, led by its part and frame.
    FrameStep,

    Model,

    Part,

    Piece,

    Step,
}

#[derive(Clone, PartialEq)]
enum Field {
    /// A count beside its label, with the counts of one column aligned right.
    Count(u64, &'static str),

    /// Text aligned left.
    Text(String),
}

/// One line of the report before its columns line up.
#[derive(Clone)]
struct ReportLine {
    kind: LineKind,

    depth: usize,

    /// The fields in column order, with `None` for a column the line leaves
    /// blank.
    fields: Vec<Option<Field>>,
}

/// Adds the part and step lines of the places to a report.
struct ReportWriter<'a> {
    state: &'a SdfState,

    sampling: &'a SdfSampling,

    place_cells: &'a [HashSet<TyVector3I32>],

    /// Each place's cells the document holds.
    place_voxels: &'a [HashSet<TyVector3I32>],

    /// Whether each place reads detached.
    detached: &'a [bool],

    /// Whether each frame of each flipbook place reads detached, empty for a
    /// place with an object.
    frame_detached: &'a [Vec<bool>],

    fill_mode: FillMode,

    /// The clarity of each material.
    clarities: &'a IdSlice<BSdfMaterial, Clarity>,

    /// How each place's grid relates to the node that holds it.
    frames: &'a [PlaceFrame],

    /// The lattice of each place's cells.
    lattice_of: &'a [usize],

    /// The places that fill each cell of a lattice at rest with a material
    /// that blocks light.
    opaque_places: &'a HashMap<(usize, TyVector3I32), Vec<usize>>,

    /// Each place's pose in the world.
    poses: &'a [TyPoseF64],

    /// The world pose of the frame that holds each place's cells.
    cell_poses: &'a [TyPoseF64],

    /// The path a line gives the place at an index.
    place_label: &'a dyn Fn(usize) -> String,

    /// The name a check line gives a step of the place at an index.
    step_label: &'a dyn Fn(usize, &SdfStep) -> String,

    /// The first place written of each part, by the part's node.
    first_places: HashMap<U32Id<BSdfHierarchyNode>, usize>,

    lines: &'a mut Vec<ReportLine>,

    /// The step lines the check block repeats.
    checks: Vec<ReportLine>,
}

impl ReportWriter<'_> {
    /// Adds the line of the place at `place_index` at `depth`, then the
    /// place's steps and child parts one level deeper. A part's steps show
    /// under its first place only.
    fn place(&mut self, place_index: usize, depth: usize) {
        let place = &self.sampling.places[place_index];
        let cells = &self.place_cells[place_index];

        let repeats = match self.first_places.get(&place.node_id) {
            Some(&first) => Some(Field::Text(format!(
                "repeats {}",
                (self.place_label)(first)
            ))),

            None => {
                self.first_places.insert(place.node_id, place_index);
                None
            }
        };

        let detached = self.detached[place_index].then(|| Field::Text("detached".to_owned()));

        let frames = place.rest_frame.map(|rest_frame| {
            Field::Text(format!(
                "{} frames, rest frame {rest_frame}",
                place.grid_indices.len()
            ))
        });

        let pose = self.poses[place_index];
        let extent = extent_fields(cells.iter().copied(), self.sampling.voxel_size);
        let posed = self.posed_field(cells.iter().copied(), place_index, &extent);

        self.lines.push(ReportLine {
            kind: LineKind::Part,
            depth,
            fields: [
                vec![
                    Some(Field::Text("part".to_owned())),
                    Some(Field::Text(
                        place.path.last().expect("a place has a part").clone(),
                    )),
                    Some(count_field(
                        self.place_voxels[place_index].len() as u64,
                        "voxel",
                        "voxels",
                    )),
                ],
                extent,
                vec![
                    Some(Field::Text(format!(
                        "pivot {}",
                        listed_meters(pose.position + pose.rotation * place.pivot)
                    ))),
                    frames,
                    posed,
                    detached,
                    repeats,
                ],
            ]
            .concat(),
        });

        self.contents(place_index, depth + 1);
    }

    /// Adds the step lines of the place at `place_index` at `depth` when the
    /// place comes first for its part, then the lines of its child parts.
    fn contents(&mut self, place_index: usize, depth: usize) {
        let place = &self.sampling.places[place_index];

        if self.first_places[&place.node_id] == place_index {
            let sampling = self.sampling;

            match place.rest_frame {
                Some(_) => {
                    for frame in 0..place.grid_indices.len() {
                        self.frame(place_index, frame, depth);
                    }
                }

                None => {
                    for &grid_index in &place.grid_indices {
                        self.steps(&sampling.grids[grid_index], place_index, None, depth);
                    }
                }
            }
        }

        for (child_index, child) in self.sampling.places.iter().enumerate() {
            if child.parent == Some(place_index) {
                self.place(child_index, depth);
            }
        }
    }

    /// Adds the line of `frame` of the flipbook place at `place_index` at
    /// `depth`, then the frame's step lines one level deeper.
    fn frame(&mut self, place_index: usize, frame: usize, depth: usize) {
        let place = &self.sampling.places[place_index];
        let grid = &self.sampling.grids[place.grid_indices[frame]];
        let cells: Vec<TyVector3I32> = live_cells(grid).collect();
        let voxels = match self.fill_mode {
            FillMode::Solid => cells.len(),

            FillMode::Surface => cells
                .iter()
                .filter(|cell| is_exposed(grid, **cell, self.clarities))
                .count(),
        };
        let detached = self.frame_detached[place_index][frame];
        let extent = extent_fields(cells.iter().copied(), self.sampling.voxel_size);
        let posed = self.posed_field(cells.iter().copied(), place_index, &extent);

        let line = |label: String| ReportLine {
            kind: LineKind::Frame,
            depth,
            fields: [
                vec![
                    Some(Field::Text(label)),
                    Some(count_field(voxels as u64, "voxel", "voxels")),
                ],
                extent.clone(),
                vec![
                    posed.clone(),
                    detached.then(|| Field::Text("detached".to_owned())),
                ],
            ]
            .concat(),
        };

        // The piece lines already show a rest frame that came loose.
        if detached && place.rest_frame != Some(frame) {
            let mut check = line(self.frame_label(place_index, frame));
            check.depth = 1;
            self.checks.push(check);
        }

        self.lines.push(line(format!("frame {frame}")));
        self.steps(grid, place_index, Some(frame), depth + 1);
    }

    /// The steps that fill `cell` of the place at `place_index` at rest from
    /// another node with a material that blocks light, each as its place, grid,
    /// and index in the grid's step list.
    fn hiding_steps(&self, place_index: usize, cell: TyVector3I32) -> Vec<(usize, usize, u32)> {
        let Some(places) = self
            .opaque_places
            .get(&(self.lattice_of[place_index], cell))
        else {
            return Vec::new();
        };

        places
            .iter()
            .filter(|&&other| self.frames[other].owner != self.frames[place_index].owner)
            .flat_map(|&other| {
                rest_grids(&self.sampling.places[other])
                    .iter()
                    .filter_map(move |&grid_index| {
                        let grid_cell = self.sampling.grids[grid_index].cell(cell)?;
                        let material_id = grid_cell.material?;

                        (self.clarities[material_id.to_usize_id()] == Clarity::Opaque).then(|| {
                            let step_index =
                                grid_cell.step.expect("a live cell holds a step's write");

                            (other, grid_index, step_index)
                        })
                    })
            })
            .collect()
    }

    /// The label a check line gives `frame` of the place at `place_index`.
    fn frame_label(&self, place_index: usize, frame: usize) -> String {
        let part = (self.place_label)(place_index);

        if part.is_empty() {
            format!("frame {frame}")
        } else {
            format!("{part} frame {frame}")
        }
    }

    /// The posed box of `cells` of the place at `place_index`, or `None`
    /// when it matches the box in `extent` because no turn moves the place.
    fn posed_field(
        &self,
        cells: impl Iterator<Item = TyVector3I32>,
        place_index: usize,
        extent: &[Option<Field>],
    ) -> Option<Field> {
        posed_bounds(
            cells,
            self.cell_poses[place_index],
            self.sampling.voxel_size,
        )
        .map(|bounds| bounds_text(&bounds))
        .filter(|posed| extent[1] != Some(Field::Text(posed.clone())))
        .map(|posed| Field::Text(format!("posed {posed}")))
    }

    /// Adds the line of each step that ran over `grid` at `depth`, and the
    /// check line of each step a review has to clear. A check line for a step
    /// of a flipbook's `frame` starts with the part and frame.
    fn steps(&mut self, grid: &SdfGrid, place_index: usize, frame: Option<usize>, depth: usize) {
        let object = &self.state.objects[grid.object_id.to_usize_id()];
        let step_name = |step_index: u32| {
            self.state.steps[object.step_ids[step_index as usize].to_usize_id()].name()
        };

        for (step_index, step_id) in object.step_ids.iter().enumerate() {
            let step = &self.state.steps[step_id.to_usize_id()];
            let record = &grid.steps[step_index];
            let kept: Vec<(TyVector3I32, bool)> = kept_cells(grid, step_index).collect();

            // A cell another node fills with a material that blocks light can
            // show either node, so it counts as shared and never as exposed.
            let mut shared = 0;
            let mut sharers: Vec<(usize, usize, u32)> = Vec::new();

            let (exposed, piece_count) = match step {
                SdfStep::Carve { .. } => (None, 0),

                _ => {
                    let mut exposed = 0;

                    for &(cell, live) in &kept {
                        if !live {
                            continue;
                        }

                        let hiders = self.hiding_steps(place_index, cell);

                        if hiders.is_empty() {
                            exposed += usize::from(is_exposed(grid, cell, self.clarities));
                            continue;
                        }

                        shared += 1;

                        sharers.extend(hiders);
                    }

                    (
                        Some(exposed),
                        face_pieces(&live_written(grid, record).collect()).len(),
                    )
                }
            };

            sharers.sort_unstable();
            sharers.dedup();

            let shared = (shared > 0).then(|| {
                let names: Vec<String> = sharers
                    .iter()
                    .map(|&(other, grid_index, step_index)| {
                        let object_id = self.sampling.grids[grid_index].object_id;
                        let object = &self.state.objects[object_id.to_usize_id()];
                        let step_id = object.step_ids[step_index as usize];

                        (self.step_label)(other, &self.state.steps[step_id.to_usize_id()])
                    })
                    .collect();

                Field::Text(format!("{shared} shared with {}", names.join(", ")))
            });

            let over = match step {
                SdfStep::Coat { .. } | SdfStep::Paint { .. }
                    if !record.overwritten_steps.is_empty() =>
                {
                    Some(Field::Text(format!(
                        "over {}",
                        names(record.overwritten_steps.iter().copied(), step_name)
                    )))
                }

                _ => None,
            };

            let lost_to: Vec<u32> = (step_index + 1..grid.steps.len())
                .filter(|&later| {
                    grid.steps[later]
                        .overwritten_steps
                        .contains(&(step_index as u32))
                })
                .map(|later| later as u32)
                .collect();
            let lost = (!lost_to.is_empty())
                .then(|| Field::Text(format!("lost to {}", names(lost_to.into_iter(), step_name))));

            let written = record.written_bounds.map(|bounds| [bounds.min, bounds.max]);

            let line = |name: String, depth: usize| ReportLine {
                kind: LineKind::Step,
                depth,
                fields: [
                    vec![
                        Some(Field::Text(step_kind(step).to_owned())),
                        Some(Field::Text(name)),
                        Some(count_field(record.written.len() as u64, "cell", "cells")),
                        Some(count_field(kept.len() as u64, "kept", "kept")),
                        exposed.map(|exposed| count_field(exposed as u64, "exposed", "exposed")),
                        (piece_count > 1).then_some(Field::Count(piece_count as u64, "pieces")),
                    ],
                    extent_fields(written.into_iter().flatten(), self.sampling.voxel_size),
                    vec![over.clone(), lost.clone(), shared.clone()],
                ]
                .concat(),
            };

            // A step in more pieces than the forms it draws has broken apart.
            let forms = match step {
                SdfStep::Add { shape_id, .. } | SdfStep::Paint { shape_id, .. } => {
                    forms(self.state, *shape_id)
                }

                SdfStep::Set { points, .. } => points.len() as u64,

                _ => 1,
            };

            if kept.is_empty() || exposed == Some(0) || piece_count as u64 > forms {
                let check = match frame {
                    Some(frame) => {
                        let line = line(step.name().to_owned(), 1);

                        ReportLine {
                            kind: LineKind::FrameStep,
                            fields: [
                                vec![Some(Field::Text(self.frame_label(place_index, frame)))],
                                line.fields,
                            ]
                            .concat(),
                            ..line
                        }
                    }

                    None => line((self.step_label)(place_index, step), 1),
                };

                self.checks.push(check);
            }

            self.lines.push(line(step.name().to_owned(), depth));
        }
    }
}

/// How many forms the shape at `shape_id` draws.
fn forms(state: &SdfState, shape_id: U32Id<BSdfShape3d>) -> u64 {
    let shape = &state.shapes3d[shape_id.to_usize_id()];
    let (shape_ids, profile_id) = shape3d_references(shape);
    let mut below = shape_ids
        .into_iter()
        .map(|shape_id| forms(state, shape_id))
        .chain(profile_id.map(|profile_id| profile_forms(state, profile_id)));

    match shape {
        SdfShape3d::Mirror { axes, .. } => {
            let reflections = match axes {
                SdfAxes3d::X | SdfAxes3d::Y | SdfAxes3d::Z => 2,
                SdfAxes3d::Xy | SdfAxes3d::Xz | SdfAxes3d::Yz => 4,
                SdfAxes3d::Xyz => 8,
            };

            reflections * below.sum::<u64>()
        }

        SdfShape3d::Repeat { count, .. } => {
            count
                .iter()
                .map(|count| u64::from(count.get()))
                .product::<u64>()
                * below.sum::<u64>()
        }

        SdfShape3d::RepeatPolar { count, .. } => u64::from(count.get()) * below.sum::<u64>(),

        // An intersect clips one operand's copies to the others.
        SdfShape3d::Intersect { .. } | SdfShape3d::SmoothIntersect { .. } => {
            below.max().expect("an intersect has a shape")
        }

        SdfShape3d::SmoothUnion { .. } | SdfShape3d::Union { .. } => below.sum(),

        // A subtract draws its base's forms, a shape over one shape or profile
        // draws that one's, and a primitive draws one.
        _ => below.next().unwrap_or(1),
    }
}

/// How many forms the 2D shape at `shape_id` draws.
fn profile_forms(state: &SdfState, shape_id: U32Id<BSdfShape2d>) -> u64 {
    let shape = &state.shapes2d[shape_id.to_usize_id()];
    let mut below = shape2d_references(shape)
        .into_iter()
        .map(|shape_id| profile_forms(state, shape_id));

    match shape {
        SdfShape2d::Mirror { axes, .. } => {
            let reflections = match axes {
                SdfAxes2d::U | SdfAxes2d::V => 2,
                SdfAxes2d::Uv => 4,
            };

            reflections * below.sum::<u64>()
        }

        SdfShape2d::Repeat { count, .. } => {
            count
                .iter()
                .map(|count| u64::from(count.get()))
                .product::<u64>()
                * below.sum::<u64>()
        }

        SdfShape2d::RepeatPolar { count, .. } => u64::from(count.get()) * below.sum::<u64>(),

        SdfShape2d::Intersect { .. } | SdfShape2d::SmoothIntersect { .. } => {
            below.max().expect("an intersect has a shape")
        }

        SdfShape2d::SmoothUnion { .. } | SdfShape2d::Union { .. } => below.sum(),

        // Each letter draws a form, so a letter in parts reads broken.
        SdfShape2d::Text { string, .. } => {
            string.chars().filter(|char| !char.is_whitespace()).count() as u64
        }

        // A subtract draws its base's forms, a shape over one shape draws that
        // one's, and a primitive draws one.
        _ => below.next().unwrap_or(1),
    }
}

/// The names `step_name` gives `step_indices`, joined by commas.
fn names<'a>(
    step_indices: impl Iterator<Item = u32>,
    step_name: impl Fn(u32) -> &'a str,
) -> String {
    step_indices.map(step_name).collect::<Vec<_>>().join(", ")
}

/// A count field labeled `singular` or `plural`.
fn count_field(count: u64, singular: &'static str, plural: &'static str) -> Field {
    Field::Count(count, if count == 1 { singular } else { plural })
}

/// A count beside its label, `singular` or `plural`.
fn count_text(count: u64, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}

/// The size and bounds fields of the box around `cells`, or two blank fields
/// for no cells.
fn extent_fields(cells: impl Iterator<Item = TyVector3I32>, voxel_size: f64) -> Vec<Option<Field>> {
    let Some((min, max)) = cells.fold(None, |bounds, cell| {
        Some(
            bounds.map_or((cell, cell), |(min, max): (TyVector3I32, TyVector3I32)| {
                (min.min(cell), max.max(cell))
            }),
        )
    }) else {
        return vec![None, None];
    };

    let size = max - min + 1;

    vec![
        Some(Field::Text(format!("{}x{}x{}", size.x, size.y, size.z))),
        Some(Field::Text(bounds_text(&Bounds3d {
            min: min.as_dvec3() * voxel_size,
            max: (max + 1).as_dvec3() * voxel_size,
        }))),
    ]
}

/// The size and bounds fields of the box in the world around `cells`, each
/// beside its lattice in `lattice_poses`. Under a turn, the box reads posed and
/// has no size in cells.
fn world_extent_fields(
    cells: impl Iterator<Item = (usize, TyVector3I32)> + Clone,
    lattice_poses: &[TyPoseF64],
    voxel_size: f64,
) -> Vec<Option<Field>> {
    let extent = extent_fields(cells.clone().map(|(_, cell)| cell), voxel_size);
    let posed = lattice_poses
        .iter()
        .enumerate()
        .filter_map(|(lattice, pose)| {
            posed_bounds(
                cells
                    .clone()
                    .filter(|(cell_lattice, _)| *cell_lattice == lattice)
                    .map(|(_, cell)| cell),
                *pose,
                voxel_size,
            )
        })
        .reduce(|bounds, lattice| bounds.union(&lattice))
        .map(|bounds| Field::Text(bounds_text(&bounds)));

    if extent[1] == posed {
        extent
    } else {
        vec![None, posed]
    }
}

/// The box in meters around `cells` posed by `pose`, or `None` for no cells.
fn posed_bounds(
    cells: impl Iterator<Item = TyVector3I32>,
    pose: TyPoseF64,
    voxel_size: f64,
) -> Option<Bounds3d> {
    let half_extents = pose
        .rotation
        .rotate_extents_abs(TyVector3F64::splat(voxel_size / 2.0));

    cells
        .map(|cell| {
            let center = (cell.as_dvec3() + 0.5) * voxel_size;

            Bounds3d::around(pose.position + pose.rotation * center, half_extents)
        })
        .reduce(|bounds, cell| bounds.union(&cell))
}

/// The world pose of each of `places`, which list each place before its
/// children. A pose composes the turns about the pivots on the place's path.
fn world_poses(places: &[SdfPlace]) -> Vec<TyPoseF64> {
    let mut poses: Vec<TyPoseF64> = Vec::with_capacity(places.len());

    for place in places {
        let base = place
            .parent
            .map_or(TyPoseF64::IDENTITY, |parent| poses[parent]);

        // The place turns `x` about its pivot to
        // `place.rotation * (x - pivot) + pivot`, and the base pose carries
        // the result.
        poses.push(TyPoseF64::new(
            base.position + base.rotation * (place.pivot - place.rotation * place.pivot),
            base.rotation * place.rotation,
        ));
    }

    poses
}

/// `bounds` as a report line shows it.
fn bounds_text(bounds: &Bounds3d) -> String {
    format!(
        "{} .. {}",
        listed_meters(bounds.min),
        listed_meters(bounds.max)
    )
}

/// The grids of `place` the model shows at rest: a flipbook's rest frame, or
/// every grid of a part with an object.
fn rest_grids(place: &SdfPlace) -> &[usize] {
    match place.rest_frame {
        Some(frame) => slice::from_ref(&place.grid_indices[frame]),
        None => &place.grid_indices,
    }
}

/// The live cells of `grid` by lattice index.
fn live_cells(grid: &SdfGrid) -> impl Iterator<Item = TyVector3I32> + '_ {
    grid_cells(grid)
        .filter(|(_, cell)| cell.material.is_some())
        .map(|(position, _)| position)
}

/// The cells of `grid` the step of `record` wrote that hold a material.
fn live_written<'a>(
    grid: &'a SdfGrid,
    record: &'a SdfStepRecord,
) -> impl Iterator<Item = TyVector3I32> + 'a {
    record
        .written
        .iter()
        .map(|&index| index as usize)
        .filter(|&index| grid.cells[index].material.is_some())
        .map(|index| grid.lattice_index(index))
}

/// The cells of `grid` whose last change came from the step at `step_index` of
/// its list, each with whether it holds a material.
fn kept_cells(
    grid: &SdfGrid,
    step_index: usize,
) -> impl Iterator<Item = (TyVector3I32, bool)> + '_ {
    grid_cells(grid)
        .filter(move |(_, cell)| cell.step == Some(step_index as u32))
        .map(|(position, cell)| (position, cell.material.is_some()))
}

/// Each cell of `grid` beside its lattice index, in a raster with x outermost.
fn grid_cells(grid: &SdfGrid) -> impl Iterator<Item = (TyVector3I32, &SdfCell)> + '_ {
    grid.cells
        .iter()
        .enumerate()
        .map(|(index, cell)| (grid.lattice_index(index), cell))
}

/// Whether each place of `sampling` reads detached: the place and its parent
/// have live cells, yet no piece holding the cells of the place or a part below
/// it holds a cell of the parent. `piece_of` holds the piece of every cell in
/// `place_cells`, beside the lattice `lattice_of` gives its place, once the
/// model splits into `piece_count` pieces.
fn detached_places(
    sampling: &SdfSampling,
    place_cells: &[&HashSet<TyVector3I32>],
    lattice_of: &[usize],
    piece_of: &HashMap<(usize, TyVector3I32), usize>,
    piece_count: usize,
) -> Vec<bool> {
    let place_count = sampling.places.len();

    if piece_count < 2 {
        return vec![false; place_count];
    }

    let mut children = vec![Vec::new(); place_count];

    for (index, place) in sampling.places.iter().enumerate() {
        if let Some(parent) = place.parent {
            children[parent].push(index);
        }
    }

    let place_pieces: Vec<HashSet<usize>> = place_cells
        .iter()
        .zip(lattice_of)
        .map(|(cells, &lattice)| {
            cells
                .iter()
                .map(|cell| piece_of[&(lattice, *cell)])
                .collect()
        })
        .collect();

    (0..place_count)
        .map(|index| {
            let Some(parent) = sampling.places[index].parent else {
                return false;
            };

            if place_cells[index].is_empty() || place_cells[parent].is_empty() {
                return false;
            }

            let mut below = vec![index];
            let mut stack = vec![index];

            while let Some(place) = stack.pop() {
                below.extend(&children[place]);
                stack.extend(&children[place]);
            }

            below
                .iter()
                .all(|&place| place_pieces[place].is_disjoint(&place_pieces[parent]))
        })
        .collect()
}

/// The face-connected groups of `cells`, from the largest. Among groups of one
/// size, the group whose first cell comes first in a raster with x outermost
/// comes first.
fn face_pieces(cells: &HashSet<TyVector3I32>) -> Vec<Vec<TyVector3I32>> {
    let mut raster: Vec<TyVector3I32> = cells.iter().copied().collect();
    raster.sort_by_key(|cell| cell.to_array());

    let mut seen = HashSet::with_capacity(cells.len());
    let mut pieces = Vec::new();

    for start in raster {
        if !seen.insert(start) {
            continue;
        }

        let mut piece = vec![start];
        let mut queue = VecDeque::from([start]);

        while let Some(cell) = queue.pop_front() {
            for face in FACE_OFFSETS {
                let neighbor = cell + face;

                if cells.contains(&neighbor) && seen.insert(neighbor) {
                    piece.push(neighbor);
                    queue.push_back(neighbor);
                }
            }
        }

        pieces.push(piece);
    }

    pieces.sort_by_key(|piece| Reverse(piece.len()));
    pieces
}

/// How a model's cells join: by faces within a lattice, and where cubes meet
/// in the world across lattices. A frame that changes one lattice's cells
/// rejoins only that lattice.
struct ModelJoins<'a> {
    lattice_poses: &'a [TyPoseF64],

    voxel_size: f64,

    /// Each lattice's face-connected pieces beside the lattice, in lattice
    /// order.
    lattice_pieces: Vec<(usize, Vec<TyVector3I32>)>,

    /// Every cell by the bucket its center falls in. Empty when the model has
    /// one lattice.
    buckets: HashMap<TyVector3I32, Vec<BucketCell>>,

    /// Pairs of lattice pieces whose cubes meet. Each pair holds the lower
    /// index first.
    meets: HashSet<(usize, usize)>,
}

/// A cell in [`ModelJoins::buckets`].
#[derive(Clone, Copy)]
struct BucketCell {
    /// The index of the cell's lattice piece.
    piece: usize,

    center: TyVector3F64,

    /// Whether the cell lies on its lattice's surface.
    surface: bool,
}

impl<'a> ModelJoins<'a> {
    /// The joins of the cells `covered` holds per lattice, posed by
    /// `lattice_poses`.
    fn new(
        covered: &'a [HashSet<TyVector3I32>],
        lattice_poses: &'a [TyPoseF64],
        voxel_size: f64,
    ) -> Self {
        let lattice_pieces = covered
            .iter()
            .enumerate()
            .flat_map(|(lattice, cells)| {
                face_pieces(cells)
                    .into_iter()
                    .map(move |piece| (lattice, piece))
            })
            .collect();

        let mut joins = ModelJoins {
            lattice_poses,
            voxel_size,
            lattice_pieces,
            buckets: HashMap::new(),
            meets: HashSet::new(),
        };

        if lattice_poses.len() < 2 {
            return joins;
        }

        for (piece, (lattice, cells)) in joins.lattice_pieces.iter().enumerate() {
            for &cell in cells {
                let center = joins.center(*lattice, cell);
                let surface = is_surface(&covered[*lattice], cell);

                joins
                    .buckets
                    .entry(bucket_of(center, voxel_size))
                    .or_default()
                    .push(BucketCell {
                        piece,
                        center,
                        surface,
                    });
            }
        }

        // Only surface cells look for contact, because where two pieces meet, a
        // surface cell of one meets a cell of the other.
        let half = voxel_size / 2.0;
        let mut meets = HashSet::new();

        for cell in joins.buckets.values().flatten().filter(|cell| cell.surface) {
            let lattice = joins.lattice_pieces[cell.piece].0;
            let rotation = lattice_poses[lattice].rotation;

            for other in joins.near(cell.center) {
                let other_lattice = joins.lattice_pieces[other.piece].0;
                let pair = (cell.piece.min(other.piece), cell.piece.max(other.piece));

                if other_lattice != lattice
                    && !meets.contains(&pair)
                    && cubes_meet(
                        cell.center,
                        rotation,
                        other.center,
                        lattice_poses[other_lattice].rotation,
                        half,
                    )
                {
                    meets.insert(pair);
                }
            }
        }

        joins.meets = meets;
        joins
    }

    /// The pieces of the model, from the largest, with each cell beside its
    /// lattice.
    fn pieces(&self) -> Vec<Vec<(usize, TyVector3I32)>> {
        let mut roots: Vec<usize> = (0..self.lattice_pieces.len()).collect();

        for &(piece, other) in &self.meets {
            join(&mut roots, piece, other);
        }

        let mut pieces: Vec<Vec<(usize, TyVector3I32)>> = Vec::new();
        let mut piece_of_root: HashMap<usize, usize> = HashMap::new();

        for (piece_index, (lattice, piece)) in self.lattice_pieces.iter().enumerate() {
            let root = root_of(&mut roots, piece_index);
            let index = *piece_of_root.entry(root).or_insert_with(|| {
                pieces.push(Vec::new());
                pieces.len() - 1
            });
            pieces[index].extend(piece.iter().map(|&cell| (*lattice, cell)));
        }

        pieces.sort_by_key(|piece| Reverse(piece.len()));
        pieces
    }

    /// The lattice pieces holding each place's cells, when the places hold
    /// `place_cells` on the lattices `lattice_of` gives them.
    fn place_pieces(
        &self,
        place_cells: &[&HashSet<TyVector3I32>],
        lattice_of: &[usize],
    ) -> Vec<HashSet<usize>> {
        let piece_of: HashMap<(usize, TyVector3I32), usize> = self
            .lattice_pieces
            .iter()
            .enumerate()
            .flat_map(|(index, (lattice, piece))| {
                piece.iter().map(move |&cell| ((*lattice, cell), index))
            })
            .collect();

        place_cells
            .iter()
            .zip(lattice_of)
            .map(|(cells, &lattice)| {
                cells
                    .iter()
                    .map(|cell| piece_of[&(lattice, *cell)])
                    .collect()
            })
            .collect()
    }

    /// Whether the place at `place_index` of `sampling` reads detached when
    /// the places hold `place_cells`, each on the lattice `lattice_of` gives
    /// it. Only places on the lattice of `place_index` may differ from rest.
    /// `rest_pieces` holds the lattice pieces of each place's rest cells.
    fn frame_detached(
        &self,
        sampling: &SdfSampling,
        place_cells: &[&HashSet<TyVector3I32>],
        lattice_of: &[usize],
        rest_pieces: &[HashSet<usize>],
        place_index: usize,
    ) -> bool {
        let Some(parent) = sampling.places[place_index].parent else {
            return false;
        };

        if place_cells[place_index].is_empty() || place_cells[parent].is_empty() {
            return false;
        }

        let lattice = lattice_of[place_index];
        let mut covered = HashSet::new();

        for (cells, _) in place_cells
            .iter()
            .zip(lattice_of)
            .filter(|&(_, &place_lattice)| place_lattice == lattice)
        {
            covered.extend(cells.iter().copied());
        }

        // The lattice's new pieces take indices past the rest pieces. The rest
        // pieces on the lattice drop out.
        let first = self.lattice_pieces.len();
        let pieces = face_pieces(&covered);
        let mut roots: Vec<usize> = (0..first + pieces.len()).collect();

        for &(piece, other) in &self.meets {
            if self.lattice_pieces[piece].0 != lattice && self.lattice_pieces[other].0 != lattice {
                join(&mut roots, piece, other);
            }
        }

        let rotation = self.lattice_poses[lattice].rotation;
        let half = self.voxel_size / 2.0;
        let mut piece_of = HashMap::with_capacity(covered.len());

        for (index, piece) in pieces.iter().enumerate() {
            for &cell in piece {
                piece_of.insert(cell, first + index);

                if self.lattice_poses.len() < 2 {
                    continue;
                }

                let cell = BucketCell {
                    piece: first + index,
                    center: self.center(lattice, cell),
                    surface: is_surface(&covered, cell),
                };

                for other in self.near(cell.center) {
                    let other_lattice = self.lattice_pieces[other.piece].0;

                    if other_lattice == lattice {
                        continue;
                    }

                    let root = root_of(&mut roots, cell.piece);
                    let other_root = root_of(&mut roots, other.piece);
                    let other_rotation = self.lattice_poses[other_lattice].rotation;

                    // Each side's surface cells look for contact.
                    if root != other_root
                        && (cell.surface
                            && cubes_meet(
                                cell.center,
                                rotation,
                                other.center,
                                other_rotation,
                                half,
                            )
                            || other.surface
                                && cubes_meet(
                                    other.center,
                                    other_rotation,
                                    cell.center,
                                    rotation,
                                    half,
                                ))
                    {
                        roots[root] = other_root;
                    }
                }
            }
        }

        let live = (0..first)
            .filter(|&piece| self.lattice_pieces[piece].0 != lattice)
            .chain(first..roots.len());
        let piece_roots: HashSet<usize> = live.map(|piece| root_of(&mut roots, piece)).collect();

        if piece_roots.len() < 2 {
            return false;
        }

        let mut roots_of = |place: usize| -> HashSet<usize> {
            if lattice_of[place] == lattice {
                place_cells[place]
                    .iter()
                    .map(|cell| root_of(&mut roots, piece_of[cell]))
                    .collect()
            } else {
                rest_pieces[place]
                    .iter()
                    .map(|&piece| root_of(&mut roots, piece))
                    .collect()
            }
        };

        let parent_roots = roots_of(parent);
        let mut stack = vec![place_index];

        while let Some(place) = stack.pop() {
            if !roots_of(place).is_disjoint(&parent_roots) {
                return false;
            }

            stack.extend(
                (0..sampling.places.len())
                    .filter(|&child| sampling.places[child].parent == Some(place)),
            );
        }

        true
    }

    /// The world center of `cell` on `lattice`.
    fn center(&self, lattice: usize, cell: TyVector3I32) -> TyVector3F64 {
        let pose = self.lattice_poses[lattice];

        pose.position + pose.rotation * ((cell.as_dvec3() + 0.5) * self.voxel_size)
    }

    /// The cells in the bucket of `center` and the buckets around it. These
    /// hold every cube that a cube at `center` can meet.
    fn near(&self, center: TyVector3F64) -> impl Iterator<Item = &BucketCell> {
        let bucket = bucket_of(center, self.voxel_size);

        (-1..=1)
            .flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| [x, y, z])))
            .filter_map(move |offset| {
                self.buckets
                    .get(&(bucket + TyVector3I32::from_array(offset)))
            })
            .flatten()
    }
}

/// Whether `cell` of `cells` lacks a neighbor across one of its faces.
fn is_surface(cells: &HashSet<TyVector3I32>, cell: TyVector3I32) -> bool {
    !FACE_OFFSETS
        .iter()
        .all(|&face| cells.contains(&(cell + face)))
}

/// The bucket a cube of side `voxel_size` centered at `center` falls in.
/// Cubes that meet have centers less than a bucket apart.
fn bucket_of(center: TyVector3F64, voxel_size: f64) -> TyVector3I32 {
    (center / (2.0 * voxel_size)).floor().as_ivec3()
}

/// Joins the sets holding `index` and `other` in the forest `roots`.
fn join(roots: &mut [usize], index: usize, other: usize) {
    let root = root_of(roots, index);
    let other_root = root_of(roots, other);

    roots[root] = other_root;
}

/// The root of the set holding `index` in the forest `roots`. Each step halves
/// the path to it.
fn root_of(roots: &mut [usize], mut index: usize) -> usize {
    while roots[index] != index {
        roots[index] = roots[roots[index]];
        index = roots[index];
    }

    index
}

/// Whether the cubes of half side `half` centered at `center` and
/// `other_center`, turned by `rotation` and `other_rotation`, overlap or touch.
fn cubes_meet(
    center: TyVector3F64,
    rotation: TyQuaternionF64,
    other_center: TyVector3F64,
    other_rotation: TyQuaternionF64,
    half: f64,
) -> bool {
    let axes = [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z];
    let edges = axes.map(|axis| rotation * axis);
    let other_edges = axes.map(|axis| other_rotation * axis);
    let offset = other_center - center;

    // Cubes that stay apart have a separating axis among the face normals and
    // the cross products of the edges.
    let normals = edges.iter().chain(&other_edges).copied().chain(
        edges
            .iter()
            .flat_map(|&edge| other_edges.iter().map(move |&other| edge.cross(other))),
    );

    !normals
        .filter(|normal| normal.length() >= ZERO_LENGTH_TOLERANCE)
        .any(|normal| {
            let normal = normal.normalize();
            let reach: f64 = edges
                .iter()
                .chain(&other_edges)
                .map(|edge| edge.dot(normal).abs())
                .sum();

            // The slack lets faces that touch meet through rounding.
            offset.dot(normal).abs() > half * (reach + 1e-9)
        })
}

/// The name a report gives the kind of `step`.
fn step_kind(step: &SdfStep) -> &'static str {
    match step {
        SdfStep::Add { .. } => "add",
        SdfStep::Carve { .. } => "carve",
        SdfStep::Coat { .. } => "coat",
        SdfStep::Paint { .. } => "paint",
        SdfStep::Set { .. } => "set",
    }
}

/// `lines` as text, with the fields of consecutive lines of one kind and depth
/// padded into columns.
fn layout(lines: &[ReportLine]) -> String {
    let mut text = String::new();
    let mut start = 0;

    while start < lines.len() {
        let end = start
            + lines[start..]
                .iter()
                .take_while(|line| {
                    line.kind == lines[start].kind && line.depth == lines[start].depth
                })
                .count();
        let group = &lines[start..end];
        let columns = group
            .iter()
            .map(|line| line.fields.len())
            .max()
            .unwrap_or(0);

        let widths: Vec<(usize, usize)> = (0..columns)
            .map(|column| {
                group
                    .iter()
                    .filter_map(|line| line.fields.get(column).and_then(Option::as_ref))
                    .fold((0, 0), |(first, second), field| match field {
                        Field::Count(count, label) => {
                            (first.max(count.to_string().len()), second.max(label.len()))
                        }

                        Field::Text(text) => (first.max(text.len()), second),
                    })
            })
            .collect();

        // A column no line of the group fills takes no space.
        let filled: Vec<usize> = (0..columns)
            .filter(|&column| {
                group
                    .iter()
                    .any(|line| matches!(line.fields.get(column), Some(Some(_))))
            })
            .collect();

        for line in group {
            let fields: Vec<String> = filled
                .iter()
                .map(|&column| {
                    let (first, second) = widths[column];

                    match line.fields.get(column).and_then(Option::as_ref) {
                        Some(Field::Count(count, label)) => {
                            format!("{count:>first$} {label:<second$}")
                        }

                        Some(Field::Text(text)) => format!("{text:<first$}"),

                        None if second > 0 => " ".repeat(first + 1 + second),

                        None => " ".repeat(first),
                    }
                })
                .collect();

            text.push_str(&"  ".repeat(line.depth));
            text.push_str(fields.join("  ").trim_end());
            text.push('\n');
        }

        start = end;
    }

    text
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        dependencies::DependenciesImpl,
        operations::sdf_doc::{
            SdfSampleOptions, add, at_size, carve, cuboid, flipbook_main, parts_main, report,
            sample, shared_leaf_main, single_part_main,
        },
        utilities::{FillMode, FlattenMode, VoxelFrame},
    };
    use branded_id::{IdVec, U32Id};
    use sdfcore::{
        SdfAxes2d, SdfAxes3d, SdfAxisRotation, SdfHierarchyNodeKind, SdfMain, SdfMaterial,
        SdfObject, SdfProperty, SdfPropertyValue, SdfRectCorners, SdfShape2d, SdfShape3d, SdfStep,
        SdfStepMaterial, SdfStepOnto,
    };
    use ty_math::{TyAxis3, TyVector2F64, TyVector3F64};

    /// The report on `main` sampled at `voxel_size` under the world frame.
    fn report_on(main: &SdfMain, voxel_size: f64, fill_mode: FillMode) -> String {
        report_sampled(main, voxel_size, fill_mode, FlattenMode::None)
    }

    /// The report on `main` sampled at `voxel_size` under the world frame for
    /// `flatten`.
    fn report_sampled(
        main: &SdfMain,
        voxel_size: f64,
        fill_mode: FillMode,
        flatten: FlattenMode,
    ) -> String {
        let options = SdfSampleOptions {
            flatten,
            ..at_size(voxel_size)
        };
        let sampling = sample(&DependenciesImpl, main, &options).unwrap();

        report(main, &sampling, fill_mode, "model.voxj").unwrap()
    }

    #[test]
    fn a_step_line_counts_the_cells_the_step_wrote_kept_and_shows() {
        let main = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [0.1, 0.075, 0.1]),
                cuboid([0.0, 0.05, 0.0], [0.1, 0.075, 0.1]),
                cuboid([0.0, 0.025, 0.0], [0.05, 0.05, 0.1]),
                cuboid([1.0, 1.0, 1.0], [1.025, 1.025, 1.025]),
            ],
            vec![
                add("block", 0, 0),
                carve("top", 1),
                SdfStep::Paint {
                    name: "band".to_string(),
                    shape_id: U32Id::from_u32(2),
                    material: SdfStepMaterial::Material(U32Id::from_u32(1)),
                    onto: SdfStepOnto::All,
                },
                SdfStep::Paint {
                    name: "miss".to_string(),
                    shape_id: U32Id::from_u32(3),
                    material: SdfStepMaterial::Material(U32Id::from_u32(1)),
                    onto: SdfStepOnto::All,
                },
            ],
        );

        assert_eq!(
            report_on(&main, 0.025, FillMode::Solid),
            "\
model.voxj  32 voxels of 0.025 m  1 piece  4x2x4  [0, 0, 0] .. [0.1, 0.05, 0.1]
  add    block  48 cells  24 kept  24 exposed  4x3x4  [0, 0, 0] .. [0.1, 0.075, 0.1]                  lost to top, band
  carve  top    16 cells  16 kept              4x1x4  [0, 0.05, 0] .. [0.1, 0.075, 0.1]
  paint  band    8 cells   8 kept   8 exposed  2x1x4  [0, 0.025, 0] .. [0.05, 0.05, 0.1]  over block
  paint  miss    0 cells   0 kept   0 exposed
check  1 line  model 32 voxels, 1 piece
  paint  miss  0 cells  0 kept  0 exposed
"
        );
    }

    #[test]
    fn parts_take_part_lines_and_separate_pieces_take_piece_lines() {
        assert_eq!(
            report_on(&parts_main(), 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  2 pieces  7x3x4  [0, 0, 0] .. [7, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  pivot [6, 0, 0]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
  piece 1  36 voxels  4x3x4  [0, 0, 0] .. [4, 3, 4]  from body, lid
  piece 2   1 voxel   1x1x1  [6, 0, 0] .. [7, 1, 1]  from pebble
check  1 line  model 37 voxels, 2 pieces
  piece 2  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  from pebble
"
        );
    }

    #[test]
    fn a_flipbook_shows_its_rest_frame_then_each_frame() {
        assert_eq!(
            report_on(&flipbook_main(), 1.0, FillMode::Solid),
            "\
model.voxj  38 voxels of 1 m  2 pieces  8x3x4  [0, 0, 0] .. [8, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  2 voxels  2x1x1  [6, 0, 0] .. [8, 1, 1]  pivot [6, 0, 0]  2 frames, rest frame 1  detached
    frame 0  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  detached
      add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
    frame 1  2 voxels  2x1x1  [6, 0, 0] .. [8, 1, 1]  detached
      add  bar  2 cells  2 kept  2 exposed  2x1x1  [6, 0, 0] .. [8, 1, 1]
  piece 1  36 voxels  4x3x4  [0, 0, 0] .. [4, 3, 4]  from body, lid
  piece 2   2 voxels  2x1x1  [6, 0, 0] .. [8, 1, 1]  from bar
check  2 lines  model 38 voxels, 2 pieces
  pebble frame 0  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  detached
  piece 2  2 voxels  2x1x1  [6, 0, 0] .. [8, 1, 1]  from bar
"
        );
    }

    #[test]
    fn the_check_block_repeats_a_frame_that_breaks_or_comes_loose() {
        // The arm rests touching the body, breaks around a gap in frame 1, and
        // stands a cell off the body in frame 2.
        let mut state = parts_main().into_state();

        for (min, max) in [
            ([4.0, 0.0, 0.0], [6.0, 1.0, 1.0]),
            ([4.0, 0.0, 0.0], [7.0, 1.0, 1.0]),
            ([5.0, 0.0, 0.0], [6.0, 1.0, 1.0]),
            ([5.0, 0.0, 0.0], [7.0, 1.0, 1.0]),
        ] {
            state.shapes3d.push(cuboid(min, max));
        }

        state.steps.extend([
            add("arm", 3, 2),
            add("arm", 4, 2),
            carve("gap", 5),
            add("arm", 6, 2),
        ]);

        for step_ids in [vec![3], vec![4, 5], vec![6]] {
            state.objects.push(SdfObject {
                name: "arm".to_owned(),
                step_ids: step_ids.into_iter().map(U32Id::from_u32).collect(),
            });
        }

        let arm = &mut state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()];
        arm.name = "arm".to_owned();
        arm.kind = SdfHierarchyNodeKind::Flipbook {
            rest_frame: 0,
            frame_ids: [3, 4, 5].map(U32Id::from_u32).to_vec(),
        };

        assert_eq!(
            report_on(&SdfMain::new(state).unwrap(), 1.0, FillMode::Solid),
            "\
model.voxj  38 voxels of 1 m  1 piece  6x3x4  [0, 0, 0] .. [6, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  arm  2 voxels  2x1x1  [4, 0, 0] .. [6, 1, 1]  pivot [6, 0, 0]  3 frames, rest frame 0
    frame 0  2 voxels  2x1x1  [4, 0, 0] .. [6, 1, 1]
      add  arm  2 cells  2 kept  2 exposed  2x1x1  [4, 0, 0] .. [6, 1, 1]
    frame 1  2 voxels  3x1x1  [4, 0, 0] .. [7, 1, 1]
      add    arm  3 cells  2 kept  2 exposed  2 pieces  3x1x1  [4, 0, 0] .. [7, 1, 1]  lost to gap
      carve  gap  1 cell   1 kept                       1x1x1  [5, 0, 0] .. [6, 1, 1]
    frame 2  2 voxels  2x1x1  [5, 0, 0] .. [7, 1, 1]  detached
      add  arm  2 cells  2 kept  2 exposed  2x1x1  [5, 0, 0] .. [7, 1, 1]
check  2 lines  model 38 voxels, 1 piece
  arm frame 1  add  arm  3 cells  2 kept  2 exposed  2 pieces  3x1x1  [4, 0, 0] .. [7, 1, 1]  lost to gap
  arm frame 2  2 voxels  2x1x1  [5, 0, 0] .. [7, 1, 1]  detached
"
        );
    }

    #[test]
    fn a_part_under_a_turn_reads_its_posed_box_and_world_pivot() {
        // The model's quarter turn about y at the origin carries +x onto -z.
        let mut state = parts_main().state().clone();
        state.hierarchy_nodes[U32Id::from_u32(2).to_usize_id()].rotation = vec![SdfAxisRotation {
            axis: TyAxis3::Y,
            degrees: 90.0,
        }];

        assert_eq!(
            report_on(&SdfMain::new(state).unwrap(), 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  2 pieces  [0, 0, -7] .. [4, 3, 0]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, -2]  posed [1, 2, -3] .. [3, 3, -1]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  pivot [0, 0, -6]  posed [0, 0, -7] .. [1, 1, -6]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
  piece 1  36 voxels  [0, 0, -4] .. [4, 3, 0]   from body, lid
  piece 2   1 voxel   [0, 0, -7] .. [1, 1, -6]  from pebble
check  1 line  model 37 voxels, 2 pieces
  piece 2  1 voxel  [0, 0, -7] .. [1, 1, -6]  from pebble
"
        );
    }

    #[test]
    fn a_part_posed_onto_its_root_reads_its_turn_once() {
        // The pebble's quarter turn about y at its pivot carries +x onto -z.
        let mut state = parts_main().state().clone();
        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].rotation = vec![SdfAxisRotation {
            axis: TyAxis3::Y,
            degrees: 90.0,
        }];

        assert_eq!(
            report_sampled(
                &SdfMain::new(state).unwrap(),
                1.0,
                FillMode::Solid,
                FlattenMode::Nodes
            ),
            "\
model.voxj  37 voxels of 1 m  2 pieces  7x3x5  [0, 0, -1] .. [7, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [6, 0, -1] .. [7, 1, 0]  pivot [6, 0, 0]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, -1] .. [7, 1, 0]
  piece 1  36 voxels  4x3x4  [0, 0, 0] .. [4, 3, 4]   from body, lid
  piece 2   1 voxel   1x1x1  [6, 0, -1] .. [7, 1, 0]  from pebble
check  1 line  model 37 voxels, 2 pieces
  piece 2  1 voxel  1x1x1  [6, 0, -1] .. [7, 1, 0]  from pebble
"
        );
    }

    /// `parts_main` with the pebble's box at `pebble`, turned `degrees` about y
    /// at `pivot`.
    fn turned_pebble(pebble: SdfShape3d, pivot: [f64; 3], degrees: f64) -> SdfMain {
        let mut state = parts_main().state().clone();
        state.shapes3d[U32Id::from_u32(2).to_usize_id()] = pebble;

        let node = &mut state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()];
        node.pivot = TyVector3F64::from_array(pivot);
        node.rotation = vec![SdfAxisRotation {
            axis: TyAxis3::Y,
            degrees,
        }];

        SdfMain::new(state).unwrap()
    }

    #[test]
    fn a_part_turned_against_its_root_reads_attached() {
        // The quarter turn carries the pebble from x 6 against the body's z 0
        // face.
        let main = turned_pebble(
            cuboid([6.0, 0.0, 0.0], [7.0, 1.0, 1.0]),
            [4.5, 0.0, 1.5],
            90.0,
        );

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  1 piece  [0, 0, -1] .. [4, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  pivot [4.5, 0, 1.5]  posed [3, 0, -1] .. [4, 1, 0]
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
check  0 lines  model 37 voxels, 1 piece
"
        );
    }

    #[test]
    fn a_part_at_an_odd_turn_reads_where_its_voxels_reach() {
        // The turn carries the pebble from x 6 into the body's corner.
        let main = turned_pebble(
            cuboid([6.0, 0.0, 0.0], [7.0, 1.0, 1.0]),
            [5.0, 0.5, 0.5],
            135.0,
        );
        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  1 piece  [0, 0, -1.267767] .. [4.646447, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  pivot [5, 0.5, 0.5]  posed [3.232233, 0, -1.267767] .. [4.646447, 1, 0.146447]
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
check  0 lines  model 37 voxels, 1 piece
"
        );

        // The turn swings the pebble off the body's x 4 face.
        let main = turned_pebble(
            cuboid([4.0, 0.0, 2.0], [5.0, 1.0, 3.0]),
            [5.5, 0.5, 2.5],
            45.0,
        );
        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  2 pieces  [0, 0, 0] .. [5.5, 3, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [4, 0, 2] .. [5, 1, 3]  pivot [5.5, 0.5, 2.5]  posed [4.085786, 0, 2.5] .. [5.5, 1, 3.914214]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [4, 0, 2] .. [5, 1, 3]
  piece 1  36 voxels  4x3x4  [0, 0, 0] .. [4, 3, 4]                    from body, lid
  piece 2   1 voxel          [4.085786, 0, 2.5] .. [5.5, 1, 3.914214]  from pebble
check  1 line  model 37 voxels, 2 pieces
  piece 2  1 voxel  [4.085786, 0, 2.5] .. [5.5, 1, 3.914214]  from pebble
"
        );
    }

    #[test]
    fn voxels_where_nodes_overlap_count_once_for_each_node() {
        // The lid sinks into the body. Apart, the two nodes share the cells,
        // which leaves the lid showing none. Flattened, the lid writes into
        // the body's node.
        let mut state = parts_main().state().clone();
        state.shapes3d[U32Id::from_u32(1).to_usize_id()] = cuboid([1.0, 1.0, 1.0], [3.0, 2.0, 3.0]);
        let main = SdfMain::new(state).unwrap();

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  2 pieces  7x2x4  [0, 0, 0] .. [7, 2, 4]
  add  body  32 cells  32 kept  28 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]  4 shared with lid
  part  lid  4 voxels  2x1x2  [1, 1, 1] .. [3, 2, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  0 exposed  2x1x2  [1, 1, 1] .. [3, 2, 3]  4 shared with body
  part  pebble  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  pivot [6, 0, 0]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
  piece 1  36 voxels  4x2x4  [0, 0, 0] .. [4, 2, 4]  from body, lid
  piece 2   1 voxel   1x1x1  [6, 0, 0] .. [7, 1, 1]  from pebble
check  2 lines  model 37 voxels, 2 pieces
  add  lid  4 cells  4 kept  0 exposed  2x1x2  [1, 1, 1] .. [3, 2, 3]  4 shared with body
  piece 2  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  from pebble
"
        );
        assert_eq!(
            report_sampled(&main, 1.0, FillMode::Solid, FlattenMode::Nodes),
            "\
model.voxj  33 voxels of 1 m  2 pieces  7x2x4  [0, 0, 0] .. [7, 2, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 1, 1] .. [3, 2, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 1, 1] .. [3, 2, 3]
  part  pebble  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  pivot [6, 0, 0]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [6, 0, 0] .. [7, 1, 1]
  piece 1  32 voxels  4x2x4  [0, 0, 0] .. [4, 2, 4]  from body, lid
  piece 2   1 voxel   1x1x1  [6, 0, 0] .. [7, 1, 1]  from pebble
check  1 line  model 33 voxels, 2 pieces
  piece 2  1 voxel  1x1x1  [6, 0, 0] .. [7, 1, 1]  from pebble
"
        );
    }

    #[test]
    fn a_flipbook_frame_inside_another_node_shares_its_cells() {
        // Both frames sit in the body's top layer. The body shares cells with
        // the rest frame only, since only the rest frame shows at rest.
        let mut state = flipbook_main().into_state();
        state.shapes3d[U32Id::from_u32(2).to_usize_id()] = cuboid([1.0, 1.0, 1.0], [2.0, 2.0, 2.0]);
        state.shapes3d[U32Id::from_u32(3).to_usize_id()] = cuboid([1.0, 1.0, 1.0], [3.0, 2.0, 2.0]);
        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].kind =
            SdfHierarchyNodeKind::Flipbook {
                rest_frame: 0,
                frame_ids: vec![U32Id::from_u32(2), U32Id::from_u32(3)],
            };
        let main = SdfMain::new(state.clone()).unwrap();

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  1 piece  4x3x4  [0, 0, 0] .. [4, 3, 4]
  add  body  32 cells  32 kept  31 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]  1 shared with pebble
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [1, 1, 1] .. [2, 2, 2]  pivot [6, 0, 0]  2 frames, rest frame 0
    frame 0  1 voxel  1x1x1  [1, 1, 1] .. [2, 2, 2]
      add  pebble  1 cell  1 kept  0 exposed  1x1x1  [1, 1, 1] .. [2, 2, 2]  1 shared with body
    frame 1  2 voxels  2x1x1  [1, 1, 1] .. [3, 2, 2]
      add  bar  2 cells  2 kept  0 exposed  2x1x1  [1, 1, 1] .. [3, 2, 2]  2 shared with body
check  2 lines  model 37 voxels, 1 piece
  pebble frame 0  add  pebble  1 cell   1 kept  0 exposed  1x1x1  [1, 1, 1] .. [2, 2, 2]  1 shared with body
  pebble frame 1  add  bar     2 cells  2 kept  0 exposed  2x1x1  [1, 1, 1] .. [3, 2, 2]  2 shared with body
"
        );

        // A see-through body hides neither frame, while the pebble still
        // blocks light in the body's cell.
        state.materials[U32Id::from_u32(0).to_usize_id()] = SdfMaterial::Material {
            properties: vec![SdfProperty {
                name: "transmission".to_string(),
                value: SdfPropertyValue::Float(1.0),
            }],
        };

        assert_eq!(
            report_on(&SdfMain::new(state).unwrap(), 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  1 piece  4x3x4  [0, 0, 0] .. [4, 3, 4]
  add  body  32 cells  32 kept  31 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]  1 shared with pebble
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [1, 1, 1] .. [2, 2, 2]  pivot [6, 0, 0]  2 frames, rest frame 0
    frame 0  1 voxel  1x1x1  [1, 1, 1] .. [2, 2, 2]
      add  pebble  1 cell  1 kept  1 exposed  1x1x1  [1, 1, 1] .. [2, 2, 2]
    frame 1  2 voxels  2x1x1  [1, 1, 1] .. [3, 2, 2]
      add  bar  2 cells  2 kept  2 exposed  2x1x1  [1, 1, 1] .. [3, 2, 2]
check  0 lines  model 37 voxels, 1 piece
"
        );
    }

    #[test]
    fn a_part_resting_on_a_sibling_reads_attached() {
        // The pebble sits on the lid and clears the body.
        let mut state = parts_main().state().clone();
        state.shapes3d[U32Id::from_u32(2).to_usize_id()] = cuboid([1.0, 3.0, 1.0], [2.0, 4.0, 2.0]);
        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].pivot =
            TyVector3F64::new(1.0, 3.0, 1.0);

        assert_eq!(
            report_on(&SdfMain::new(state).unwrap(), 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  1 piece  4x4x4  [0, 0, 0] .. [4, 4, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 2, 1] .. [3, 3, 3]  pivot [2, 2, 2]
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 2, 1] .. [3, 3, 3]
  part  pebble  1 voxel  1x1x1  [1, 3, 1] .. [2, 4, 2]  pivot [1, 3, 1]
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [1, 3, 1] .. [2, 4, 2]
check  0 lines  model 37 voxels, 1 piece
"
        );
    }

    #[test]
    fn parts_floating_together_off_their_parent_read_detached() {
        // The lid hovers a cell above the body, and the pebble sits on the lid.
        let mut state = parts_main().state().clone();
        state.shapes3d[U32Id::from_u32(1).to_usize_id()] = cuboid([1.0, 3.0, 1.0], [3.0, 4.0, 3.0]);
        state.shapes3d[U32Id::from_u32(2).to_usize_id()] = cuboid([1.0, 4.0, 1.0], [2.0, 5.0, 2.0]);
        state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].pivot =
            TyVector3F64::new(2.0, 3.0, 2.0);
        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].pivot =
            TyVector3F64::new(1.0, 4.0, 1.0);

        assert_eq!(
            report_on(&SdfMain::new(state).unwrap(), 1.0, FillMode::Solid),
            "\
model.voxj  37 voxels of 1 m  2 pieces  4x5x4  [0, 0, 0] .. [4, 5, 4]
  add  body  32 cells  32 kept  32 exposed  4x2x4  [0, 0, 0] .. [4, 2, 4]
  part  lid  4 voxels  2x1x2  [1, 3, 1] .. [3, 4, 3]  pivot [2, 3, 2]  detached
    add  lid  4 cells  4 kept  4 exposed  2x1x2  [1, 3, 1] .. [3, 4, 3]
  part  pebble  1 voxel  1x1x1  [1, 4, 1] .. [2, 5, 2]  pivot [1, 4, 1]  detached
    add  pebble  1 cell  1 kept  1 exposed  1x1x1  [1, 4, 1] .. [2, 5, 2]
  piece 1  32 voxels  4x2x4  [0, 0, 0] .. [4, 2, 4]  from body
  piece 2   5 voxels  2x2x2  [1, 3, 1] .. [3, 5, 3]  from lid, pebble
check  1 line  model 37 voxels, 2 pieces
  piece 2  5 voxels  2x2x2  [1, 3, 1] .. [3, 5, 3]  from lid, pebble
"
        );
    }

    #[test]
    fn a_step_line_counts_its_pieces_and_the_steps_that_took_its_cells() {
        // The cut splits the bar, and the stain recolors both halves.
        let main = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [5.0, 1.0, 1.0]),
                cuboid([2.0, 0.0, 0.0], [3.0, 1.0, 1.0]),
            ],
            vec![
                add("bar", 0, 0),
                carve("cut", 1),
                SdfStep::Paint {
                    name: "stain".to_string(),
                    shape_id: U32Id::from_u32(0),
                    material: SdfStepMaterial::Material(U32Id::from_u32(1)),
                    onto: SdfStepOnto::All,
                },
            ],
        );

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  4 voxels of 1 m  2 pieces  5x1x1  [0, 0, 0] .. [5, 1, 1]
  add    bar    5 cells  0 kept  0 exposed  2 pieces  5x1x1  [0, 0, 0] .. [5, 1, 1]            lost to cut, stain
  carve  cut    1 cell   1 kept                       1x1x1  [2, 0, 0] .. [3, 1, 1]
  paint  stain  4 cells  4 kept  4 exposed  2 pieces  5x1x1  [0, 0, 0] .. [5, 1, 1]  over bar
  piece 1  2 voxels  2x1x1  [0, 0, 0] .. [2, 1, 1]  from bar, stain
  piece 2  2 voxels  2x1x1  [3, 0, 0] .. [5, 1, 1]  from bar, stain
check  3 lines  model 4 voxels, 2 pieces
  add    bar    5 cells  0 kept  0 exposed  2 pieces  5x1x1  [0, 0, 0] .. [5, 1, 1]            lost to cut, stain
  paint  stain  4 cells  4 kept  4 exposed  2 pieces  5x1x1  [0, 0, 0] .. [5, 1, 1]  over bar
  piece 2  2 voxels  2x1x1  [3, 0, 0] .. [5, 1, 1]  from bar, stain
"
        );
    }

    #[test]
    fn an_opaque_cell_beside_a_clarities_one_reads_exposed() {
        // The rock sits inside the water.
        let mut state = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [3.0, 3.0, 3.0]),
                cuboid([1.0, 1.0, 1.0], [2.0, 2.0, 2.0]),
            ],
            vec![add("water", 0, 1), add("rock", 1, 0)],
        )
        .state()
        .clone();
        state.materials[U32Id::from_u32(1).to_usize_id()] = SdfMaterial::Material {
            properties: vec![SdfProperty {
                name: "transmission".to_string(),
                value: SdfPropertyValue::Float(1.0),
            }],
        };

        assert_eq!(
            report_on(&SdfMain::new(state).unwrap(), 1.0, FillMode::Solid),
            "\
model.voxj  27 voxels of 1 m  1 piece  3x3x3  [0, 0, 0] .. [3, 3, 3]
  add  water  27 cells  26 kept  26 exposed  3x3x3  [0, 0, 0] .. [3, 3, 3]  lost to rock
  add  rock    1 cell    1 kept   1 exposed  1x1x1  [1, 1, 1] .. [2, 2, 2]
check  0 lines  model 27 voxels, 1 piece
"
        );
    }

    #[test]
    fn the_check_block_repeats_a_step_that_keeps_cells_and_shows_none() {
        let main = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [3.0, 3.0, 3.0]),
                cuboid([1.0, 1.0, 1.0], [2.0, 2.0, 2.0]),
            ],
            vec![add("block", 0, 0), add("core", 1, 1)],
        );

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  27 voxels of 1 m  1 piece  3x3x3  [0, 0, 0] .. [3, 3, 3]
  add  block  27 cells  26 kept  26 exposed  3x3x3  [0, 0, 0] .. [3, 3, 3]  lost to core
  add  core    1 cell    1 kept   0 exposed  1x1x1  [1, 1, 1] .. [2, 2, 2]
check  1 line  model 27 voxels, 1 piece
  add  core  1 cell  1 kept  0 exposed  1x1x1  [1, 1, 1] .. [2, 2, 2]
"
        );
    }

    #[test]
    fn copies_in_their_own_pieces_leave_the_step_out_and_fold_their_piece_lines() {
        // Two posts stand on the slab, and two links float off each end.
        let mirrored = |shape_id| SdfShape3d::Mirror {
            shape_id: U32Id::from_u32(shape_id),
            axes: SdfAxes3d::X,
            center: TyVector3F64::ZERO,
        };
        let main = single_part_main(
            vec![
                cuboid([-3.0, 0.0, 0.0], [3.0, 1.0, 1.0]),
                cuboid([1.0, 1.0, 0.0], [2.0, 2.0, 1.0]),
                mirrored(1),
                cuboid([5.0, 0.0, 0.0], [6.0, 1.0, 1.0]),
                mirrored(3),
            ],
            vec![add("slab", 0, 0), add("posts", 2, 0), add("links", 4, 0)],
        );

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  10 voxels of 1 m  3 pieces  12x2x1  [-6, 0, 0] .. [6, 2, 1]
  add  slab   6 cells  6 kept  6 exposed            6x1x1   [-3, 0, 0] .. [3, 1, 1]
  add  posts  2 cells  2 kept  2 exposed  2 pieces  4x1x1   [-2, 1, 0] .. [2, 2, 1]
  add  links  2 cells  2 kept  2 exposed  2 pieces  12x1x1  [-6, 0, 0] .. [6, 1, 1]
  piece 1  8 voxels  6x2x1  [-3, 0, 0] .. [3, 2, 1]   from slab, posts
  piece 2  1 voxel   1x1x1  [-6, 0, 0] .. [-5, 1, 1]  from links
  piece 3  1 voxel   1x1x1  [5, 0, 0] .. [6, 1, 1]    from links
check  1 line  model 10 voxels, 3 pieces
  2 pieces  1 voxel each  12x1x1  [-6, 0, 0] .. [6, 1, 1]  from links
"
        );
    }

    #[test]
    fn union_operands_and_set_points_in_no_more_pieces_than_forms_leave_the_step_out() {
        // Two posts stand on the slab, a cap tops one, and two links float off
        // each end.
        let main = single_part_main(
            vec![
                cuboid([-3.0, 0.0, 0.0], [3.0, 1.0, 1.0]),
                cuboid([-2.0, 1.0, 0.0], [-1.0, 2.0, 1.0]),
                cuboid([1.0, 1.0, 0.0], [2.0, 2.0, 1.0]),
                cuboid([-2.0, 2.0, 0.0], [-1.0, 3.0, 1.0]),
                SdfShape3d::Union {
                    shape_ids: vec![U32Id::from_u32(1), U32Id::from_u32(2), U32Id::from_u32(3)],
                },
            ],
            vec![
                add("slab", 0, 0),
                add("posts", 4, 0),
                SdfStep::Set {
                    name: "links".to_string(),
                    points: vec![
                        TyVector3F64::new(-5.5, 0.5, 0.5),
                        TyVector3F64::new(5.5, 0.5, 0.5),
                    ],
                    size: 1.0,
                    material: SdfStepMaterial::Material(U32Id::from_u32(0)),
                },
            ],
        );

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  11 voxels of 1 m  3 pieces  12x3x1  [-6, 0, 0] .. [6, 3, 1]
  add  slab   6 cells  6 kept  6 exposed            6x1x1   [-3, 0, 0] .. [3, 1, 1]
  add  posts  3 cells  3 kept  3 exposed  2 pieces  4x2x1   [-2, 1, 0] .. [2, 3, 1]
  set  links  2 cells  2 kept  2 exposed  2 pieces  12x1x1  [-6, 0, 0] .. [6, 1, 1]
  piece 1  9 voxels  6x3x1  [-3, 0, 0] .. [3, 3, 1]   from slab, posts
  piece 2  1 voxel   1x1x1  [-6, 0, 0] .. [-5, 1, 1]  from links
  piece 3  1 voxel   1x1x1  [5, 0, 0] .. [6, 1, 1]    from links
check  1 line  model 11 voxels, 3 pieces
  2 pieces  1 voxel each  12x1x1  [-6, 0, 0] .. [6, 1, 1]  from links
"
        );
    }

    #[test]
    fn clipped_and_cut_operands_keep_their_forms() {
        // Two bands clip to the post as hoops, and two rungs beside it lose
        // their far ends.
        let main = single_part_main(
            vec![
                cuboid([0.0, 0.0, 0.0], [1.0, 4.0, 1.0]),
                cuboid([-1.0, 0.0, 0.0], [2.0, 1.0, 1.0]),
                cuboid([-1.0, 2.0, 0.0], [2.0, 3.0, 1.0]),
                SdfShape3d::Union {
                    shape_ids: vec![U32Id::from_u32(1), U32Id::from_u32(2)],
                },
                SdfShape3d::Intersect {
                    shape_ids: vec![U32Id::from_u32(0), U32Id::from_u32(3)],
                },
                cuboid([1.0, 0.0, 0.0], [3.0, 1.0, 1.0]),
                cuboid([1.0, 2.0, 0.0], [3.0, 3.0, 1.0]),
                SdfShape3d::Union {
                    shape_ids: vec![U32Id::from_u32(5), U32Id::from_u32(6)],
                },
                cuboid([2.0, 0.0, 0.0], [3.0, 3.0, 1.0]),
                SdfShape3d::Subtract {
                    base_id: U32Id::from_u32(7),
                    cutter_ids: vec![U32Id::from_u32(8)],
                },
            ],
            vec![add("post", 0, 0), add("hoops", 4, 0), add("rungs", 9, 0)],
        );

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  6 voxels of 1 m  1 piece  2x4x1  [0, 0, 0] .. [2, 4, 1]
  add  post   4 cells  2 kept  2 exposed            1x4x1  [0, 0, 0] .. [1, 4, 1]  lost to hoops
  add  hoops  2 cells  2 kept  2 exposed  2 pieces  1x3x1  [0, 0, 0] .. [1, 3, 1]
  add  rungs  2 cells  2 kept  2 exposed  2 pieces  1x3x1  [1, 0, 0] .. [2, 3, 1]
check  0 lines  model 6 voxels, 1 piece
"
        );
    }

    #[test]
    fn a_profile_counts_its_forms() {
        // Two posts extruded from one mirrored square stand on the slab.
        let mut state = single_part_main(
            vec![cuboid([-3.0, 0.0, 0.0], [3.0, 1.0, 1.0])],
            vec![add("slab", 0, 0)],
        )
        .into_state();
        state.shapes2d = IdVec::from_vec(vec![
            SdfShape2d::Rect {
                min: TyVector2F64::new(1.0, 1.0),
                max: TyVector2F64::new(2.0, 2.0),
                corners: SdfRectCorners::Round { radius: 0.0 },
            },
            SdfShape2d::Mirror {
                shape_id: U32Id::from_u32(0),
                axes: SdfAxes2d::U,
                center: TyVector2F64::ZERO,
            },
        ]);
        state.shapes3d.push(SdfShape3d::Extrude {
            profile_id: U32Id::from_u32(1),
            axis: TyAxis3::Z,
            from: 0.0,
            to: 1.0,
        });
        state.steps.push(add("posts", 1, 0));
        state.objects[U32Id::from_u32(0).to_usize_id()]
            .step_ids
            .push(U32Id::from_u32(1));
        let main = SdfMain::new(state).unwrap();

        assert_eq!(
            report_on(&main, 1.0, FillMode::Solid),
            "\
model.voxj  8 voxels of 1 m  1 piece  6x2x1  [-3, 0, 0] .. [3, 2, 1]
  add  slab   6 cells  6 kept  6 exposed            6x1x1  [-3, 0, 0] .. [3, 1, 1]
  add  posts  2 cells  2 kept  2 exposed  2 pieces  4x1x1  [-2, 1, 0] .. [2, 2, 1]
check  0 lines  model 8 voxels, 1 piece
"
        );
    }

    #[test]
    fn the_surface_fill_thins_the_voxel_counts_to_the_shell() {
        let main = single_part_main(vec![cuboid([0.0; 3], [3.0; 3])], vec![add("block", 0, 0)]);

        assert_eq!(
            report_on(&main, 1.0, FillMode::Surface),
            "\
model.voxj  26 voxels of 1 m  1 piece  3x3x3  [0, 0, 0] .. [3, 3, 3]
  add  block  27 cells  27 kept  26 exposed  3x3x3  [0, 0, 0] .. [3, 3, 3]
check  0 lines  model 26 voxels, 1 piece
"
        );
    }

    #[test]
    fn a_part_in_several_places_shows_its_steps_under_the_first() {
        assert_eq!(
            report_on(&shared_leaf_main(2.0), 1.0, FillMode::Solid),
            "\
model.voxj  2 voxels of 1 m  2 pieces  3x3x1  [0, 0, 0] .. [3, 3, 1]
  part  a  0 voxels  pivot [2.5, 0, 0]
    part  leaf  1 voxel  1x1x1  [2, 0, 0] .. [3, 1, 1]  pivot [2.5, 0, 0]
      add  cube  1 cell  1 kept  1 exposed  1x1x1  [2, 0, 0] .. [3, 1, 1]
  part  b  0 voxels  pivot [0.5, 2, 0]
    part  leaf  1 voxel  1x1x1  [0, 2, 0] .. [1, 3, 1]  pivot [0.5, 2, 0]  repeats a/leaf
  piece 1  1 voxel  1x1x1  [0, 2, 0] .. [1, 3, 1]  from b/leaf/cube
  piece 2  1 voxel  1x1x1  [2, 0, 0] .. [3, 1, 1]  from a/leaf/cube
check  1 line  model 2 voxels, 2 pieces
  piece 2  1 voxel  1x1x1  [2, 0, 0] .. [3, 1, 1]  from a/leaf/cube
"
        );
    }

    #[test]
    fn the_report_needs_world_grids_with_their_writes_recorded() {
        let main = parts_main();

        for (frame, record_writes, message) in [
            (
                VoxelFrame::World,
                false,
                "report must read grids sampled with their writes recorded",
            ),
            (
                VoxelFrame::Local,
                true,
                "report must read grids sampled under the world frame, not the local frame",
            ),
        ] {
            let options = SdfSampleOptions {
                frame,
                record_writes,
                ..at_size(1.0)
            };
            let sampling = sample(&DependenciesImpl, &main, &options).unwrap();

            assert_eq!(
                report(&main, &sampling, FillMode::Solid, "model.voxj")
                    .unwrap_err()
                    .to_string(),
                message
            );
        }
    }
}
