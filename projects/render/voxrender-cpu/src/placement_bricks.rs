use crate::BrickMask;
use std::collections::HashMap;
use voxrender::RenderScene;

/// The brick mask of each placement's object, in the scene's placement order.
/// Placements of one object share its mask.
pub struct PlacementBricks {
    masks: Vec<BrickMask>,

    /// The index in `masks` of each placement's mask.
    of_placement: Vec<usize>,
}

impl PlacementBricks {
    /// The masks of `scene`'s placements.
    pub fn new(scene: &RenderScene) -> Self {
        let mut masks = Vec::new();
        let mut of_object = HashMap::new();

        let of_placement = scene
            .iter_placements()
            .map(|(_, placement)| {
                *of_object.entry(placement.object_id).or_insert_with(|| {
                    let object = scene
                        .object(placement.object_id)
                        .expect("a placement's object is one of the scene's");

                    masks.push(BrickMask::new(object));
                    masks.len() - 1
                })
            })
            .collect();

        PlacementBricks {
            masks,
            of_placement,
        }
    }

    /// The mask of the placement at `index` in the scene's order.
    pub fn get(&self, index: usize) -> &BrickMask {
        &self.masks[self.of_placement[index]]
    }
}
