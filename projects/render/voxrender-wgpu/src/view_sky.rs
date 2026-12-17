use crate::{ViewEye, storage_words, to_word};
use bytemuck::{Pod, Zeroable};
use ty_math::{TyMatrix4x4F64, TyQuaternionF64, TyVector3F64};
use voxrender::{RenderReflections, RenderSky, SkyBackgroundKind};
use wgpu::{
    BindGroupEntry, BindGroupLayoutEntry, BindingResource, BindingType, Buffer, BufferDescriptor,
    BufferUsages, Device, Extent3d, Origin3d, Queue, Sampler, SamplerBindingType,
    SamplerDescriptor, ShaderStages, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
    TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
    TextureView, TextureViewDescriptor, TextureViewDimension,
};

/// The words `box_sky.wgsl` reads a sprite's place from.
const SPRITE_WORDS: usize = 12;

/// A scene's sky in the buffer and the texture `box_sky.wgsl` reads.
pub struct ViewSky {
    /// The buffer `box_sky.wgsl` binds as `sky_words`.
    pub words: Buffer,

    texture: TextureView,

    sampler: Sampler,

    kind: SkyBackgroundKind,

    reflections: RenderReflections,

    /// `SkyView::background`.
    background: [u32; 3],

    strength: f32,
}

/// `box_sky.wgsl`'s `SkyView`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyView {
    drawn: [[f32; 16]; 2],

    shown: [[f32; 16]; 2],

    background: [u32; 3],

    strength: f32,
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
            sampler: device.create_sampler(&SamplerDescriptor {
                label: Some("view sky"),
                ..SamplerDescriptor::default()
            }),
            kind: sky.background_kind(),
            reflections: sky.reflections(),
            background: [sky.width(), to_word(levels), to_word(sky.sprites().len())],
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
        };

        queue.write_buffer(buffer, 0, bytemuck::bytes_of(&view));
    }

    /// The sky's kind of background.
    pub fn kind(&self) -> SkyBackgroundKind {
        self.kind
    }

    /// What the scene's reflections read.
    pub fn reflections(&self) -> RenderReflections {
        self.reflections
    }

    /// The WGSL that binds a background of `kind` at `binding` and its
    /// sampler at the next, then defines `box_sky.wgsl`'s `sky_pixel` and
    /// `SKY_PER_RADIAN` for it.
    pub fn background_wgsl(kind: SkyBackgroundKind, binding: u32) -> String {
        let (texture, lookup) = match kind {
            SkyBackgroundKind::Cube => ("texture_cube<f32>", include_str!("sky_cube.wgsl")),
            SkyBackgroundKind::Equirect => {
                ("texture_2d_array<f32>", include_str!("sky_equirect.wgsl"))
            }
        };

        format!(
            "@group(0) @binding({binding}) var sky_background: {texture};\n\
             @group(0) @binding({}) var sky_sampler: sampler;\n{lookup}",
            binding + 1
        )
    }

    /// The layout of the background at `binding` and its sampler at the
    /// next, as [`background_wgsl`](Self::background_wgsl) binds them.
    pub fn background_layout(&self, binding: u32) -> [BindGroupLayoutEntry; 2] {
        [
            BindGroupLayoutEntry {
                binding,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: false },
                    view_dimension: view_dimension(self.kind),
                    multisampled: false,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: binding + 1,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Sampler(SamplerBindingType::NonFiltering),
                count: None,
            },
        ]
    }

    /// The background at `binding` and its sampler at the next, as
    /// [`background_layout`](Self::background_layout) lays them out.
    pub fn background_bindings(&self, binding: u32) -> [BindGroupEntry<'_>; 2] {
        [
            BindGroupEntry {
                binding,
                resource: BindingResource::TextureView(&self.texture),
            },
            BindGroupEntry {
                binding: binding + 1,
                resource: BindingResource::Sampler(&self.sampler),
            },
        ]
    }
}

/// How the shaders view a background of `kind`.
fn view_dimension(kind: SkyBackgroundKind) -> TextureViewDimension {
    match kind {
        SkyBackgroundKind::Cube => TextureViewDimension::Cube,
        SkyBackgroundKind::Equirect => TextureViewDimension::D2Array,
    }
}

/// `sky`'s background as an sRGB texture with a layer for each of its images
/// and a mip for each of its levels.
fn background_texture(device: &Device, queue: &Queue, sky: &RenderSky) -> TextureView {
    let width = sky.width();
    let kind = sky.background_kind();

    let (height, layers): (u32, usize) = match kind {
        SkyBackgroundKind::Cube => (width, 6),
        SkyBackgroundKind::Equirect => (width / 2, 1),
    };

    // `sky_cube.wgsl` reads the faces toward +Z and -Z from each other's
    // layers.
    let layer_of = |image: u32| match (kind, image) {
        (SkyBackgroundKind::Cube, 4) => 5,
        (SkyBackgroundKind::Cube, 5) => 4,
        _ => image,
    };

    let texture = device.create_texture(&TextureDescriptor {
        label: Some("view sky"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: to_word(layers),
        },
        mip_level_count: to_word(sky.level_count()),
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: Some(view_dimension(kind)),
    });

    for level in 0..sky.level_count() {
        let pixels = sky.level_pixels(level).expect("the level is the sky's");
        let bytes: Vec<u8> = (pixels.iter())
            .flat_map(|pixel| [pixel.red, pixel.green, pixel.blue, u8::MAX])
            .collect();
        let [level_width, level_height] = [width >> level, height >> level];
        for (image, bytes) in bytes.chunks_exact(bytes.len() / layers).enumerate() {
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: to_word(level),
                    origin: Origin3d {
                        x: 0,
                        y: 0,
                        z: layer_of(to_word(image)),
                    },
                    aspect: TextureAspect::All,
                },
                bytes,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * level_width),
                    rows_per_image: Some(level_height),
                },
                Extent3d {
                    width: level_width,
                    height: level_height,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    texture.create_view(&TextureViewDescriptor {
        dimension: Some(view_dimension(kind)),
        ..TextureViewDescriptor::default()
    })
}
