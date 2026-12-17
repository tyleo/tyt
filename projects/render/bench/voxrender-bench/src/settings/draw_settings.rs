use std::collections::BTreeMap;
use voxrender_wgpu::LampShading;

/// How a command's views draw. `K` holds the detail and the part: a number
/// held still, or a [`BudgetKnob`](crate::settings::BudgetKnob) the Quest
/// gallery's budget can move.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawSettings<K> {
    /// The fewest pixels a voxel spans before a coarser copy of its object
    /// draws in its place.
    pub detail: K,

    /// The part of the target's width and height each frame draws at, where the
    /// views keep a history.
    pub history: Option<K>,

    /// The degrees each eye's field of view can turn before the view's boxes
    /// need a new sort.
    pub turn_slack: f64,

    /// The most point and spot lights shaded per pixel that reach one tile.
    pub tile_lights: usize,

    /// How the point and spot lights shade.
    pub lamp_shading: LampShading,

    /// The shading of each light, by its index, over `lamp_shading`.
    pub lamp_shadings: BTreeMap<usize, LampShading>,
}
