use crate::{BoxView, HeadsetEye, HeadsetStand, Result, ViewEye, ViewTarget};
use ty_math::{TyQuaternionF64, TyVector3F64};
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
        self.boxes.draw_at(part)
    }

    /// Sets the pixels a cell spans under which coarser copies draw, as
    /// [`BoxView::merge_under`] does.
    pub fn merge_under(&mut self, detail: f64) -> Result<()> {
        self.boxes.merge_under(detail)
    }

    /// Readies the next draw for `eyes`, the headset's left eye and then
    /// its right.
    pub fn prepare(&mut self, queue: &Queue, eyes: &[HeadsetEye; 2]) {
        let turn = self.stand.rotation();

        let eyes = eyes.map(|eye| {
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
        });

        self.boxes.prepare(queue, &eyes, self.stand.scale);
    }

    /// Encodes a frame over `target`, as [`BoxView::encode`] does.
    pub fn encode(&self, encoder: &mut CommandEncoder, target: &ViewTarget<'_>, clear: Color) {
        self.boxes.encode(encoder, target, clear);
    }
}
