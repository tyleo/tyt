use branded_id::U32Id;
use std::collections::HashMap;
use voxcore::{BVoxObject, VoxMain};
use voxrender_wgpu::TileMover;

/// What moves each placement of a document's objects in a view.
pub struct ViewMovers {
    /// The document's objects, in its order.
    pub(crate) object_ids: Vec<U32Id<BVoxObject>>,

    /// Each object's place among [`object_ids`](Self::object_ids).
    pub(crate) places: HashMap<U32Id<BVoxObject>, usize>,

    /// Each object's movers, in the order of its placements.
    pub(crate) movers: Vec<Vec<TileMover>>,
}

impl ViewMovers {
    /// The movers of `document`'s objects, as
    /// [`ModelTiles::mark_movers`](voxrender_wgpu::ModelTiles::mark_movers)
    /// returns them for the document. Panics unless `movers` holds a list
    /// for each of the document's objects.
    pub fn new(document: &VoxMain, movers: Vec<Vec<TileMover>>) -> Self {
        let object_ids: Vec<_> = document.iter_objects().map(|(id, _)| id).collect();

        assert_eq!(
            object_ids.len(),
            movers.len(),
            "the movers hold a list for each of the document's objects"
        );

        let places = (object_ids.iter().enumerate())
            .map(|(place, &id)| (id, place))
            .collect();

        Self {
            object_ids,
            places,
            movers,
        }
    }
}
