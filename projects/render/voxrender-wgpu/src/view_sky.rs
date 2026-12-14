use crate::{ViewEye, storage_words, to_word};
use bytemuck::{Pod, Zeroable};
use ty_math::{TyMatrix4x4F64, TyQuaternionF64, TyVector3F64};
use voxrender::{RenderSky, SkyBackgroundKind};
use wgpu::{
    Buffer, BufferDescriptor, BufferUsages, Device, Extent3d, Origin3d, Queue,
    TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect, TextureDescriptor,
    TextureDimension, TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
    TextureViewDimension,
};

/// The words `box_sky.wgsl` reads a sprite's place from.
const SPRITE_WORDS: usize = 12;

/// A scene's sky in the buffer and the texture `box_sky.wgsl` reads.
pub struct ViewSky {
    /// The buffer `box_sky.wgsl` binds as `sky_words`.
    pub words: Buffer,

    /// The texture `box_sky.wgsl` binds as `sky_background`.
    pub texture: TextureView,

    /// `SkyView::background`.
    background: [u32; 4],

    strength: f32,
}

/// `box_sky.wgsl`'s `SkyView`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyView {
    drawn: [[f32; 16]; 2],

    shown: [[f32; 16]; 2],

    background: [u32; 4],

    strength: f32,

    /// What fills the WGSL struct out to its size.
    pad: [f32; 3],
}

impl ViewSky {
    /// `sky` in a storage buffer and a texture that `queue` fills, with
    /// `rotations` holding each of its sprites' rotations in order.
    pub fn new(
        device: &Device,
        queue: &Queue,
        sky: &RenderSky,
        rotations: &[TyQuaternionF64],
    ) -> Self {
        let levels = sky.level_count();
        let equirect = sky.background_kind() == SkyBackgroundKind::Equirect;
        let narrow = |vector: TyVector3F64| vector.as_vec3().to_array().map(f32::to_bits);

        let mut first_pixel = sky.sprites().len() * SPRITE_WORDS;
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

        words.extend(
            (sky.sprites().iter())
                .flat_map(|sprite| &sprite.pixels)
                .map(|pixel| u32::from_le_bytes([pixel.red, pixel.green, pixel.blue, pixel.alpha])),
        );

        ViewSky {
            words: storage_words(device, "view sky", &words, 1),
            texture: background_texture(device, queue, sky),
            background: [
                sky.width(),
                to_word(levels),
                to_word(sky.sprites().len()),
                u32::from(equirect),
            ],
            strength: sky.strength() as f32,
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
            pad: [0.0; 3],
        };

        queue.write_buffer(buffer, 0, bytemuck::bytes_of(&view));
    }
}

/// `sky`'s background as an sRGB texture with a layer for each of its images
/// and a mip for each of its levels.
fn background_texture(device: &Device, queue: &Queue, sky: &RenderSky) -> TextureView {
    let width = sky.width();

    let (height, layers) = match sky.background_kind() {
        SkyBackgroundKind::Cube => (width, 6),
        SkyBackgroundKind::Equirect => (width / 2, 1),
    };

    let texture = device.create_texture(&TextureDescriptor {
        label: Some("view sky"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: layers,
        },
        mip_level_count: to_word(sky.level_count()),
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: Some(TextureViewDimension::D2Array),
    });

    for level in 0..sky.level_count() {
        let pixels = sky.level_pixels(level).expect("the level is the sky's");
        let bytes: Vec<u8> = (pixels.iter())
            .flat_map(|pixel| [pixel.red, pixel.green, pixel.blue, u8::MAX])
            .collect();
        let [level_width, level_height] = [width >> level, height >> level];

        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &texture,
                mip_level: to_word(level),
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &bytes,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * level_width),
                rows_per_image: Some(level_height),
            },
            Extent3d {
                width: level_width,
                height: level_height,
                depth_or_array_layers: layers,
            },
        );
    }

    texture.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..TextureViewDescriptor::default()
    })
}
