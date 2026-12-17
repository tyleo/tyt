use crate::{Error, HeadsetEye, HeadsetStand, Result};
use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3F64};
use voxrender_wgpu::{BoxView, TileMover, ViewEye, ViewTarget};
use wgpu::{Color, CommandEncoder, Queue, TextureFormat};

/// A [`BoxView`] of a scene around a headset's wearer.
pub struct HeadsetView {
    boxes: BoxView,

    /// Where the headset's tracking space sits in the scene.
    pub stand: HeadsetStand,
}

impl HeadsetView {
    /// The depth format, as [`BoxView::DEPTH`] has it.
    pub const DEPTH: TextureFormat = BoxView::DEPTH;

    /// The view of `boxes`' scene from `stand`.
    pub fn new(boxes: BoxView, stand: HeadsetStand) -> Self {
        HeadsetView { boxes, stand }
    }

    /// The clear color, as [`BoxView::sky`] gives it.
    pub fn sky(&self) -> Color {
        self.boxes.sky()
    }

    /// Sets the part of the target's width and height the next frames'
    /// boxes draw at, as [`BoxView::draw_at`] does.
    pub fn draw_at(&mut self, part: f64) -> Result<()> {
        self.boxes.draw_at(part).map_err(Error::Renderer)
    }

    /// Sets the pixels a cell spans under which coarser copies draw, as
    /// [`BoxView::merge_under`] does.
    pub fn merge_under(&mut self, detail: f64) -> Result<()> {
        self.boxes.merge_under(detail).map_err(Error::Renderer)
    }

    /// The boxes the view draws.
    pub fn boxes_mut(&mut self) -> &mut BoxView {
        &mut self.boxes
    }

    /// Moves the placement `mover` marks, as [`BoxView::move_to`] does.
    pub fn move_to(&mut self, mover: TileMover, transform: TyTransformF64) {
        self.boxes.move_to(mover, transform);
    }

    /// Readies the next draw for `eyes`, the headset's left eye and then
    /// its right, and for `insets`, the views of its foveated inset where
    /// the view draws them.
    pub fn prepare(
        &mut self,
        queue: &Queue,
        eyes: &[HeadsetEye; 2],
        insets: Option<&[HeadsetEye; 2]>,
    ) {
        let turn = self.stand.rotation();

        let pair = |eyes: &[HeadsetEye; 2]| {
            eyes.map(|eye| {
                let [x, y, z] = eye.position.map(f64::from);
                let [left, right, up, down] = eye.tangents.map(f64::from);
                let rotation = TyQuaternionF64::from_array(eye.rotation.map(f64::from));

                ViewEye::new(
                    self.stand.to_scene(TyVector3F64::new(x, y, z)),
                    turn * rotation,
                    left,
                    right,
                    up,
                    down,
                )
            })
        };

        let pairs: Vec<_> = [eyes].into_iter().chain(insets).map(pair).collect();

        self.boxes.prepare(queue, &pairs, self.stand.scale);
    }

    /// Encodes a frame over `targets`, as [`BoxView::encode`] does.
    pub fn encode(&self, encoder: &mut CommandEncoder, targets: &[ViewTarget<'_>], clear: Color) {
        self.boxes.encode(encoder, targets, clear);
    }
}
