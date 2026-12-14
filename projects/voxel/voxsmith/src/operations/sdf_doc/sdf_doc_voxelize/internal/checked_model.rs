use crate::{
    Error, Result,
    operations::sdf_doc::{
        ArgumentCheck, EntryPaths, SdfMaterialProperties, SdfPlace, SdfShapes, check_document,
        check_shape_boxes, collect_places, meters, resolve_materials, sample_voxel_size,
        text_outlines,
    },
    utilities::GridResolution,
};
use branded_id::{IdVec, IteratorExt};
use sdfcore::{BSdfMaterial, SdfEntryId, SdfMain, SdfStep};

/// A model that passed sampling's checks, with the parts sampling reads.
pub struct CheckedModel {
    /// Every place of every part, each before its children, from the first
    /// root part.
    pub places: Vec<SdfPlace>,

    /// The properties of each material of the model.
    pub materials: IdVec<BSdfMaterial, SdfMaterialProperties>,

    /// The model's shapes, with the outline of each text shape.
    pub shapes: SdfShapes,

    /// The edge length of one cell, in meters.
    pub voxel_size: f64,
}

impl CheckedModel {
    /// The model `main` checked for sampling at `resolution`. Errors on the
    /// first failed check.
    pub fn new(main: &SdfMain, resolution: GridResolution) -> Result<Self> {
        let state = main.state();

        if let Some(clip) = state.clips.iter().next() {
            return Err(Error::invalid(format!(
                "clip {:?}: voxelize cannot carry a clip",
                clip.name
            )));
        }

        let places = collect_places(state);

        let flipbook = places.iter().find(|place| {
            state.hierarchy_nodes[place.node_id.to_usize_id()]
                .child_object_ids()
                .is_none()
        });

        if let Some(place) = flipbook {
            return Err(Error::invalid(format!(
                "{}: voxelize cannot sample a flipbook part",
                place.path.join("/")
            )));
        }

        let paths = EntryPaths::new(state, &places);

        check_document(state, &places, &paths)?;
        let materials = resolve_materials(state, &paths)?;

        let shapes = SdfShapes::new(main, text_outlines(main, &paths)?);
        check_shape_boxes(state, &shapes, &paths)?;

        let voxel_size = sample_voxel_size(state, &places, &shapes, resolution)?;

        for (step_id, step) in state.steps.iter().enumerate_ids() {
            if let SdfStep::Coat { depth, .. } = step {
                ArgumentCheck::new("coat")
                    .at_least(
                        "depth",
                        *depth,
                        voxel_size,
                        &format!("at least the voxel size {}", meters(voxel_size)),
                    )
                    .map_err(|message| {
                        Error::invalid(format!(
                            "{}: {message}",
                            paths.of(SdfEntryId::Step(step_id))
                        ))
                    })?;
            }
        }

        Ok(Self {
            places,
            materials,
            shapes,
            voxel_size,
        })
    }
}
