use crate::LampShading;
use std::collections::BTreeMap;

/// How a [`BoxView`](crate::BoxView) draws its scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewOptions {
    /// The most bytes of the scene's tiles a page holds. Without it, a page
    /// holds what one of the device's storage bindings does.
    pub page_bytes: Option<u64>,

    /// The fewest pixels one of an object's cells spans before a coarser
    /// copy's cells draw in its place. Zero draws every object's cells.
    pub detail: f64,

    /// The part of the target's width and height the view's boxes draw at
    /// under a history. A history mixes each frame's pixels with what the
    /// frames before showed of the same points. At a part under 1, a frame
    /// draws fewer pixels than the target holds, and the history holds the
    /// rest. Without a part, the view keeps no history.
    /// [`BoxView::draw_at`](crate::BoxView::draw_at) can then have a frame
    /// draw at a smaller part, and at none larger.
    pub history: Option<f64>,

    /// Whether the view draws a second pair of eyes, the views of a
    /// headset's foveated inset, after the first. Each pair draws to a
    /// target of its own and picks its coarser copies by the inset's pixels.
    pub insets: bool,

    /// The eyes' detail under [`insets`](Self::insets), in multiples of the
    /// inset's. At 1 the eyes pick the inset's coarser copies, which keeps
    /// an object's voxels one size across the inset's edge. Over 1 they pick
    /// coarser copies than the inset.
    pub eyes_detail: f64,

    /// How many degrees each eye's field of view can turn before the
    /// view's boxes need a new sort. A sort leaves out the boxes no eye
    /// sees within that turn. A head that turns past it before the next
    /// sort lands makes its frame wait for the sort.
    pub turn_slack: f64,

    /// Whether the movers' shadows follow them each frame. Without it, no
    /// still tile takes a mover's shadow, and a mover keeps the shadows it
    /// took where the view was built.
    pub mover_shadows: bool,

    /// The most point and spot lights shaded per pixel that reach one tile
    /// of 16 by 16 by 16 cells. Each one a tile takes costs its pixels a
    /// light's shading. A scene that puts more on a tile errors.
    pub tile_lights: usize,

    /// How the point and spot lights shade where
    /// [`lamp_shadings`](Self::lamp_shadings) holds no shading for them.
    pub lamp_shading: LampShading,

    /// The shadings of some point and spot lights, by each one's index
    /// among the scene's lights. A view errors on an index with no point or
    /// spot light.
    pub lamp_shadings: BTreeMap<usize, LampShading>,
}

impl ViewOptions {
    /// The default [`turn_slack`](Self::turn_slack).
    pub const TURN_SLACK: f64 = 20.0;

    /// The default [`tile_lights`](Self::tile_lights).
    pub const TILE_LIGHTS: usize = 8;
}
