use crate::{ViewEye, storage_words, to_word};
use bytemuck::{Pod, Zeroable};
use ty_math::{TyMatrix4x4F64, TyQuaternionF64, TyVector3F64};
use voxrender::{RenderSky, SkyBackgroundKind};
use wgpu::{Buffer, BufferDescriptor, BufferUsages, Device, Queue};

/// The words `box_sky.wgsl` reads a sprite's place from.
const SPRITE_WORDS: usize = 12;

/// A scene's sky in the storage buffer `box_sky.wgsl` reads.
pub struct ViewSky {
    /// The buffer `box_sky.wgsl` binds as `sky_words`.
    pub words: Buffer,

    /// `SkyView::background`.
    background: [u32; 4],

    strength: f32,

    /// `SkyView::equirect`.
    equirect: u32,
}

/// `box_sky.wgsl`'s `SkyView`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyView {
    drawn: [[f32; 16]; 2],

    shown: [[f32; 16]; 2],

    background: [u32; 4],

    strength: f32,

    equirect: u32,

    /// What fills the WGSL struct out to its size.
    pad: [f32; 2],
}

impl ViewSky {
    /// `sky` in a storage buffer, with `rotations` holding each of its
    /// sprites' rotations in order.
    pub fn new(device: &Device, sky: &RenderSky, rotations: &[TyQuaternionF64]) -> Self {
        let levels = sky.level_count();
        let narrow = |vector: TyVector3F64| vector.as_vec3().to_array().map(f32::to_bits);

        let background_words: Vec<u32> = (0..levels)
            .flat_map(|level| sky.level_pixels(level).expect("the level is the sky's"))
            .map(|pixel| u32::from_le_bytes([pixel.red, pixel.green, pixel.blue, u8::MAX]))
            .collect();

        let first_background = sky.sprites().len() * SPRITE_WORDS;
        let mut first_pixel = first_background + background_words.len();
        let mut words = Vec::new();

        for (sprite, &rotation) in sky.sprites().iter().zip(rotations) {
            let [center, right, up] = [TyVector3F64::Z, -TyVector3F64::X, TyVector3F64::Y]
                .map(|axis| narrow(rotation * axis));
            let tangent = ((sprite.width / 2.0).tan() as f32).to_bits();

            words.extend(center);
            words.push(tangent);
            words.extend(right);
            words.push(sprite.side);
            words.extend(up);
            words.push(to_word(first_pixel));

            first_pixel += sprite.pixels.len();
        }

        words.extend(background_words);

        words.extend(
            (sky.sprites().iter())
                .flat_map(|sprite| &sprite.pixels)
                .map(|pixel| u32::from_le_bytes([pixel.red, pixel.green, pixel.blue, pixel.alpha])),
        );

        ViewSky {
            words: storage_words(device, "view sky", &words, 1),
            background: [
                sky.width(),
                to_word(levels),
                to_word(sky.sprites().len()),
                to_word(first_background),
            ],
            strength: sky.strength() as f32,
            equirect: u32::from(sky.background_kind() == SkyBackgroundKind::Equirect),
        }
    }

    /// The uniform buffer of a pair of eyes' view of the sky, which
    /// [`write`](Self::write) fills.
    pub fn view_buffer(device: &Device) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: Some("view sky"),
            size: size_of::<SkyView>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Writes `eyes`' view of the sky to `buffer`, with the boxes drawing
    /// through each eye's clip matrix after `shift`.
    pub fn write(
        &self,
        queue: &Queue,
        buffer: &Buffer,
        eyes: &[ViewEye; 2],
        shift: TyMatrix4x4F64,
    ) {
        // With the eye moved to the origin first, the inverse carries a clip
        // point to a point along its direction from the eye.
        let toward = |eye: &ViewEye, shift: TyMatrix4x4F64| {
            (shift * eye.world_to_clip * TyMatrix4x4F64::from_translation(eye.position))
                .inverse()
                .to_cols_array()
                .map(|value| value as f32)
        };

        let view = SkyView {
            drawn: eyes.map(|eye| toward(&eye, shift)),
            shown: eyes.map(|eye| toward(&eye, TyMatrix4x4F64::IDENTITY)),
            background: self.background,
            strength: self.strength,
            equirect: self.equirect,
            pad: [0.0; 2],
        };

        queue.write_buffer(buffer, 0, bytemuck::bytes_of(&view));
    }
}
